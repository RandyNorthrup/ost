// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// wlinject: inject pointer and keyboard input through a Wayland compositor, the way real input
// arrives, so test runs can click, hover, scroll and press keys in OST (and other apps) without
// a person at the screen.
//
// Backends (picked from what the compositor offers, or with --backend):
//   kwin  org_kde_kwin_fake_input (KWin / KDE Plasma): absolute pointer in global logical
//         coordinates, buttons, wheel, keys and keysyms. KWin only lets a client bind it when a
//         .desktop file whose Exec is this binary lists it in X-KDE-Wayland-Interfaces
//         (install.sh writes one).
//   wlr   zwlr_virtual_pointer_v1 + zwp_virtual_keyboard_v1 (sway, Hyprland and other wlroots
//         compositors): absolute pointer mapped over the output layout, buttons, wheel, keys.
//
// Usage: wlinject [--backend kwin|wlr] [--quiet] <command> [args] [<command> [args] ...]
//   move X Y            pointer to global logical position X,Y
//   rmove DX DY         relative pointer move
//   down [BTN] | up [BTN] | click [BTN] [COUNT]     BTN: left (default), right, middle, back, forward;
//                       e.g. "down move 400 300 up" drags with the left button
//   wheel NOTCHES [h]   wheel notches (positive = down / right), 15 units per notch
//   key COMBO           e.g. ctrl+alt+t, Escape, Return, shift+Tab, keycode:28
//   keydown NAME | keyup NAME
//   type TEXT           types TEXT (US-ASCII through the keymap; any text with KWin's keysyms)
//   sleep MS
//   stamp [LABEL]       (LABEL: any word that isn't a command) prints "stamp LABEL <CLOCK_REALTIME ns> <CLOCK_MONOTONIC ns>"
//   outputs             prints the outputs' logical geometry (name x y w h)
// Every command is flushed and round-tripped before the next, so they land in order.
//
// wlinject --hold keeps a virtual pointer and keyboard alive until it is killed. On a compositor
// with no real input devices (a headless sandbox) the seat only offers a pointer and keyboard
// while some device exists; without a holder, each wlinject run would add the seat's pointer
// just in time and clients would miss the first events (and lose hover when it exits).
#define _GNU_SOURCE
#include <ctype.h>
#include <errno.h>
#include <linux/input-event-codes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>
#include <wayland-client.h>
#include <xkbcommon/xkbcommon.h>

#include "fake-input-client-protocol.h"
#include "virtual-keyboard-unstable-v1-client-protocol.h"
#include "wlr-virtual-pointer-unstable-v1-client-protocol.h"
#include "xdg-output-unstable-v1-client-protocol.h"

#define MAX_OUTPUTS 16
#define WHEEL_UNITS_PER_NOTCH 15.0

struct output {
  struct wl_output *wl;
  struct zxdg_output_v1 *xdg;
  char name[64];
  int32_t x, y, w, h;
};

static struct {
  struct wl_display *display;
  struct wl_registry *registry;
  struct wl_seat *seat;
  struct org_kde_kwin_fake_input *fake;
  uint32_t fake_version;
  struct zwlr_virtual_pointer_manager_v1 *vptr_mgr;
  struct zwp_virtual_keyboard_manager_v1 *vkbd_mgr;
  struct zxdg_output_manager_v1 *xdg_output_mgr;
  struct zwlr_virtual_pointer_v1 *vptr;
  struct zwp_virtual_keyboard_v1 *vkbd;
  struct output outputs[MAX_OUTPUTS];
  int n_outputs;
  bool use_kwin;
  bool quiet;
  struct xkb_context *xkb_ctx;
  struct xkb_keymap *keymap;
  struct xkb_state *xkb_state;
} g;

static void die(const char *fmt, const char *arg) {
  fprintf(stderr, "wlinject: ");
  fprintf(stderr, fmt, arg);
  fputc('\n', stderr);
  exit(1);
}

static uint32_t now_ms(void) {
  struct timespec ts;
  clock_gettime(CLOCK_MONOTONIC, &ts);
  return (uint32_t)(ts.tv_sec * 1000 + ts.tv_nsec / 1000000);
}

static long long clock_ns(clockid_t c) {
  struct timespec ts;
  clock_gettime(c, &ts);
  return (long long)ts.tv_sec * 1000000000LL + ts.tv_nsec;
}

// ---- outputs (logical geometry through xdg-output) ----
static void xdg_pos(void *d, struct zxdg_output_v1 *o, int32_t x, int32_t y) {
  (void)o;
  struct output *out = d;
  out->x = x;
  out->y = y;
}
static void xdg_size(void *d, struct zxdg_output_v1 *o, int32_t w, int32_t h) {
  (void)o;
  struct output *out = d;
  out->w = w;
  out->h = h;
}
static void xdg_done(void *d, struct zxdg_output_v1 *o) { (void)d, (void)o; }
static void xdg_name(void *d, struct zxdg_output_v1 *o, const char *name) {
  (void)o;
  struct output *out = d;
  snprintf(out->name, sizeof out->name, "%s", name);
}
static void xdg_desc(void *d, struct zxdg_output_v1 *o, const char *s) { (void)d, (void)o, (void)s; }
static const struct zxdg_output_v1_listener xdg_output_listener = {
    .logical_position = xdg_pos, .logical_size = xdg_size, .done = xdg_done, .name = xdg_name, .description = xdg_desc};

static void registry_global(void *d, struct wl_registry *r, uint32_t name, const char *iface, uint32_t version) {
  (void)d;
  if (strcmp(iface, wl_seat_interface.name) == 0 && !g.seat) {
    g.seat = wl_registry_bind(r, name, &wl_seat_interface, 1);
  } else if (strcmp(iface, org_kde_kwin_fake_input_interface.name) == 0) {
    g.fake_version = version < 6 ? version : 6;
    g.fake = wl_registry_bind(r, name, &org_kde_kwin_fake_input_interface, g.fake_version);
  } else if (strcmp(iface, zwlr_virtual_pointer_manager_v1_interface.name) == 0) {
    g.vptr_mgr = wl_registry_bind(r, name, &zwlr_virtual_pointer_manager_v1_interface, 1);
  } else if (strcmp(iface, zwp_virtual_keyboard_manager_v1_interface.name) == 0) {
    g.vkbd_mgr = wl_registry_bind(r, name, &zwp_virtual_keyboard_manager_v1_interface, 1);
  } else if (strcmp(iface, zxdg_output_manager_v1_interface.name) == 0) {
    g.xdg_output_mgr = wl_registry_bind(r, name, &zxdg_output_manager_v1_interface, version < 3 ? version : 3);
  } else if (strcmp(iface, wl_output_interface.name) == 0 && g.n_outputs < MAX_OUTPUTS) {
    g.outputs[g.n_outputs++].wl = wl_registry_bind(r, name, &wl_output_interface, 1);
  }
}
static void registry_remove(void *d, struct wl_registry *r, uint32_t name) { (void)d, (void)r, (void)name; }
static const struct wl_registry_listener registry_listener = {.global = registry_global, .global_remove = registry_remove};

static void layout_box(int32_t *x0, int32_t *y0, int32_t *w, int32_t *h) {
  int32_t minx = 0, miny = 0, maxx = 0, maxy = 0;
  for (int i = 0; i < g.n_outputs; i++) {
    struct output *o = &g.outputs[i];
    if (i == 0 || o->x < minx) minx = o->x;
    if (i == 0 || o->y < miny) miny = o->y;
    if (i == 0 || o->x + o->w > maxx) maxx = o->x + o->w;
    if (i == 0 || o->y + o->h > maxy) maxy = o->y + o->h;
  }
  *x0 = minx;
  *y0 = miny;
  *w = maxx - minx;
  *h = maxy - miny;
}

// ---- keyboard ----
struct named_key {
  const char *name;
  uint32_t code;
};
static const struct named_key named_keys[] = {
    {"ctrl", KEY_LEFTCTRL}, {"control", KEY_LEFTCTRL}, {"rctrl", KEY_RIGHTCTRL}, {"alt", KEY_LEFTALT},
    {"altgr", KEY_RIGHTALT}, {"shift", KEY_LEFTSHIFT}, {"rshift", KEY_RIGHTSHIFT}, {"super", KEY_LEFTMETA},
    {"meta", KEY_LEFTMETA}, {"win", KEY_LEFTMETA}, {"esc", KEY_ESC}, {"escape", KEY_ESC}, {"enter", KEY_ENTER},
    {"return", KEY_ENTER}, {"tab", KEY_TAB}, {"space", KEY_SPACE}, {"backspace", KEY_BACKSPACE},
    {"delete", KEY_DELETE}, {"del", KEY_DELETE}, {"insert", KEY_INSERT}, {"home", KEY_HOME}, {"end", KEY_END},
    {"pageup", KEY_PAGEUP}, {"prior", KEY_PAGEUP}, {"pagedown", KEY_PAGEDOWN}, {"next", KEY_PAGEDOWN},
    {"up", KEY_UP}, {"down", KEY_DOWN}, {"left", KEY_LEFT}, {"right", KEY_RIGHT}, {"menu", KEY_COMPOSE},
    {"print", KEY_SYSRQ}, {"capslock", KEY_CAPSLOCK}, {"minus", KEY_MINUS}, {"equal", KEY_EQUAL},
    {"comma", KEY_COMMA}, {"period", KEY_DOT}, {"dot", KEY_DOT}, {"slash", KEY_SLASH}, {"semicolon", KEY_SEMICOLON},
    {"apostrophe", KEY_APOSTROPHE}, {"grave", KEY_GRAVE}, {"bracketleft", KEY_LEFTBRACE},
    {"bracketright", KEY_RIGHTBRACE}, {"backslash", KEY_BACKSLASH}, {"f1", KEY_F1}, {"f2", KEY_F2}, {"f3", KEY_F3},
    {"f4", KEY_F4}, {"f5", KEY_F5}, {"f6", KEY_F6}, {"f7", KEY_F7}, {"f8", KEY_F8}, {"f9", KEY_F9}, {"f10", KEY_F10},
    {"f11", KEY_F11}, {"f12", KEY_F12},
};
static const uint32_t letter_codes[26] = {KEY_A, KEY_B, KEY_C, KEY_D, KEY_E, KEY_F, KEY_G, KEY_H, KEY_I,
                                          KEY_J, KEY_K, KEY_L, KEY_M, KEY_N, KEY_O, KEY_P, KEY_Q, KEY_R,
                                          KEY_S, KEY_T, KEY_U, KEY_V, KEY_W, KEY_X, KEY_Y, KEY_Z};
static const uint32_t digit_codes[10] = {KEY_0, KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9};

static uint32_t key_code(const char *name) {
  if (strncmp(name, "keycode:", 8) == 0) return (uint32_t)strtoul(name + 8, NULL, 0);
  char low[32];
  size_t n = strlen(name);
  if (n >= sizeof low) die("unknown key '%s'", name);
  for (size_t i = 0; i <= n; i++) low[i] = (char)tolower((unsigned char)name[i]);
  if (n == 1 && low[0] >= 'a' && low[0] <= 'z') return letter_codes[low[0] - 'a'];
  if (n == 1 && low[0] >= '0' && low[0] <= '9') return digit_codes[low[0] - '0'];
  for (size_t i = 0; i < sizeof named_keys / sizeof named_keys[0]; i++)
    if (strcmp(low, named_keys[i].name) == 0) return named_keys[i].code;
  die("unknown key '%s'", name);
  return 0;
}

static void setup_keymap(void) {
  if (g.keymap) return;
  g.xkb_ctx = xkb_context_new(XKB_CONTEXT_NO_FLAGS);
  // rules/model/layout from XKB_DEFAULT_* or the system defaults (us)
  g.keymap = xkb_keymap_new_from_names(g.xkb_ctx, NULL, XKB_KEYMAP_COMPILE_NO_FLAGS);
  if (!g.keymap) die("%s", "cannot compile an xkb keymap");
  g.xkb_state = xkb_state_new(g.keymap);
}

static void ensure_vkbd(void) {
  if (g.vkbd) return;
  if (!g.vkbd_mgr || !g.seat) die("%s", "the compositor offers no virtual keyboard");
  setup_keymap();
  char *s = xkb_keymap_get_as_string(g.keymap, XKB_KEYMAP_FORMAT_TEXT_V1);
  size_t len = strlen(s) + 1;
  int fd = memfd_create("wlinject-keymap", MFD_CLOEXEC);
  if (fd < 0 || write(fd, s, len) != (ssize_t)len) die("%s", "cannot write the keymap");
  g.vkbd = zwp_virtual_keyboard_manager_v1_create_virtual_keyboard(g.vkbd_mgr, g.seat);
  zwp_virtual_keyboard_v1_keymap(g.vkbd, WL_KEYBOARD_KEYMAP_FORMAT_XKB_V1, fd, (uint32_t)len);
  free(s);
  wl_display_roundtrip(g.display);
  close(fd);
}

static void send_key(uint32_t code, bool down) {
  if (g.use_kwin) {
    if (g.fake_version < 4) die("%s", "KWin's fake input is too old for keys");
    org_kde_kwin_fake_input_keyboard_key(g.fake, code, down ? 1 : 0);
  } else {
    ensure_vkbd();
    zwp_virtual_keyboard_v1_key(g.vkbd, now_ms(), code, down ? WL_KEYBOARD_KEY_STATE_PRESSED : WL_KEYBOARD_KEY_STATE_RELEASED);
    xkb_state_update_key(g.xkb_state, code + 8, down ? XKB_KEY_DOWN : XKB_KEY_UP);
    zwp_virtual_keyboard_v1_modifiers(g.vkbd, xkb_state_serialize_mods(g.xkb_state, XKB_STATE_MODS_DEPRESSED),
                                      xkb_state_serialize_mods(g.xkb_state, XKB_STATE_MODS_LATCHED),
                                      xkb_state_serialize_mods(g.xkb_state, XKB_STATE_MODS_LOCKED),
                                      xkb_state_serialize_layout(g.xkb_state, XKB_STATE_LAYOUT_EFFECTIVE));
  }
}

static void sync_display(void) {
  if (wl_display_roundtrip(g.display) < 0) die("%s", "lost the Wayland connection");
}

static void key_combo(const char *combo) {
  char buf[128];
  snprintf(buf, sizeof buf, "%s", combo);
  uint32_t codes[8];
  int n = 0;
  for (char *tok = strtok(buf, "+"); tok && n < 8; tok = strtok(NULL, "+")) codes[n++] = key_code(tok);
  for (int i = 0; i < n; i++) {
    send_key(codes[i], true);
    sync_display();
  }
  for (int i = n - 1; i >= 0; i--) {
    send_key(codes[i], false);
    sync_display();
  }
}

// keycode (evdev) and whether Shift is needed for a keysym in the local keymap
static bool find_keysym(xkb_keysym_t sym, uint32_t *code, bool *shift) {
  setup_keymap();
  xkb_keycode_t min = xkb_keymap_min_keycode(g.keymap), max = xkb_keymap_max_keycode(g.keymap);
  for (xkb_level_index_t level = 0; level < 2; level++) {
    for (xkb_keycode_t kc = min; kc <= max; kc++) {
      const xkb_keysym_t *syms;
      int n = xkb_keymap_key_get_syms_by_level(g.keymap, kc, 0, level, &syms);
      for (int i = 0; i < n; i++)
        if (syms[i] == sym) {
          *code = kc - 8;
          *shift = level == 1;
          return true;
        }
    }
  }
  return false;
}

static uint32_t next_utf8(const char **p) {
  const unsigned char *s = (const unsigned char *)*p;
  uint32_t cp;
  int len;
  if (s[0] < 0x80) cp = s[0], len = 1;
  else if ((s[0] & 0xe0) == 0xc0) cp = s[0] & 0x1f, len = 2;
  else if ((s[0] & 0xf0) == 0xe0) cp = s[0] & 0x0f, len = 3;
  else cp = s[0] & 0x07, len = 4;
  for (int i = 1; i < len; i++) {
    if ((s[i] & 0xc0) != 0x80) die("%s", "invalid UTF-8 in text");
    cp = (cp << 6) | (s[i] & 0x3f);
  }
  *p += len;
  return cp;
}

static void type_text(const char *text) {
  const char *p = text;
  while (*p) {
    uint32_t cp = next_utf8(&p);
    xkb_keysym_t sym = cp == '\n' ? XKB_KEY_Return : cp == '\t' ? XKB_KEY_Tab : xkb_utf32_to_keysym(cp);
    if (g.use_kwin && g.fake_version >= 6) {
      org_kde_kwin_fake_input_keyboard_keysym(g.fake, sym, 1);
      org_kde_kwin_fake_input_keyboard_keysym(g.fake, sym, 0);
      sync_display();
      continue;
    }
    uint32_t code;
    bool shift;
    if (!find_keysym(sym, &code, &shift)) {
      char c[8];
      snprintf(c, sizeof c, "U+%04X", cp);
      die("no key types %s in this keymap", c);
    }
    if (shift) send_key(KEY_LEFTSHIFT, true);
    send_key(code, true);
    send_key(code, false);
    if (shift) send_key(KEY_LEFTSHIFT, false);
    sync_display();
  }
}

// ---- pointer ----
static void ensure_vptr(void) {
  if (g.vptr) return;
  if (!g.vptr_mgr) die("%s", "the compositor offers no virtual pointer");
  g.vptr = zwlr_virtual_pointer_manager_v1_create_virtual_pointer(g.vptr_mgr, g.seat);
}

static void pointer_abs(double x, double y) {
  if (g.use_kwin) {
    org_kde_kwin_fake_input_pointer_motion_absolute(g.fake, wl_fixed_from_double(x), wl_fixed_from_double(y));
    return;
  }
  ensure_vptr();
  int32_t x0, y0, w, h;
  layout_box(&x0, &y0, &w, &h);
  if (w <= 0 || h <= 0) die("%s", "no output geometry (xdg-output missing?)");
  double rx = x - x0, ry = y - y0;
  if (rx < 0 || ry < 0 || rx >= w || ry >= h) die("%s", "point outside the output layout");
  zwlr_virtual_pointer_v1_motion_absolute(g.vptr, now_ms(), (uint32_t)rx, (uint32_t)ry, (uint32_t)w, (uint32_t)h);
  zwlr_virtual_pointer_v1_frame(g.vptr);
}

static void pointer_rel(double dx, double dy) {
  if (g.use_kwin) {
    org_kde_kwin_fake_input_pointer_motion(g.fake, wl_fixed_from_double(dx), wl_fixed_from_double(dy));
    return;
  }
  ensure_vptr();
  zwlr_virtual_pointer_v1_motion(g.vptr, now_ms(), wl_fixed_from_double(dx), wl_fixed_from_double(dy));
  zwlr_virtual_pointer_v1_frame(g.vptr);
}

static bool is_button_name(const char *b) {
  return b && (strcmp(b, "left") == 0 || strcmp(b, "right") == 0 || strcmp(b, "middle") == 0 || strcmp(b, "back") == 0 ||
               strcmp(b, "forward") == 0);
}

static bool is_command(const char *c) {
  static const char *const commands[] = {"move", "rmove", "down", "up", "click", "wheel", "key", "keydown", "keyup", "type", "sleep", "stamp", "outputs"};
  for (size_t k = 0; k < sizeof commands / sizeof commands[0]; k++)
    if (strcmp(c, commands[k]) == 0) return true;
  return false;
}

static uint32_t button_code(const char *b) {
  if (!b || strcmp(b, "left") == 0) return BTN_LEFT;
  if (strcmp(b, "right") == 0) return BTN_RIGHT;
  if (strcmp(b, "middle") == 0) return BTN_MIDDLE;
  if (strcmp(b, "back") == 0) return BTN_SIDE;
  if (strcmp(b, "forward") == 0) return BTN_EXTRA;
  die("unknown button '%s'", b);
  return 0;
}

static void pointer_button(uint32_t btn, bool down) {
  if (g.use_kwin) {
    org_kde_kwin_fake_input_button(g.fake, btn, down ? WL_POINTER_BUTTON_STATE_PRESSED : WL_POINTER_BUTTON_STATE_RELEASED);
    return;
  }
  ensure_vptr();
  zwlr_virtual_pointer_v1_button(g.vptr, now_ms(), btn, down ? WL_POINTER_BUTTON_STATE_PRESSED : WL_POINTER_BUTTON_STATE_RELEASED);
  zwlr_virtual_pointer_v1_frame(g.vptr);
}

static void pointer_wheel(double notches, bool horizontal) {
  uint32_t axis = horizontal ? WL_POINTER_AXIS_HORIZONTAL_SCROLL : WL_POINTER_AXIS_VERTICAL_SCROLL;
  double value = notches * WHEEL_UNITS_PER_NOTCH;
  if (g.use_kwin) {
    org_kde_kwin_fake_input_axis(g.fake, axis, wl_fixed_from_double(value));
    return;
  }
  ensure_vptr();
  zwlr_virtual_pointer_v1_axis_source(g.vptr, WL_POINTER_AXIS_SOURCE_WHEEL);
  zwlr_virtual_pointer_v1_axis_discrete(g.vptr, now_ms(), axis, wl_fixed_from_double(value), (int32_t)notches);
  zwlr_virtual_pointer_v1_frame(g.vptr);
}

static const char *need(int argc, char **argv, int i, const char *cmd) {
  if (i >= argc) die("'%s' needs an argument", cmd);
  return argv[i];
}

int main(int argc, char **argv) {
  const char *backend = NULL;
  bool hold = false;
  int i = 1;
  for (; i < argc && strncmp(argv[i], "--", 2) == 0; i++) {
    if (strcmp(argv[i], "--backend") == 0 && i + 1 < argc) backend = argv[++i];
    else if (strcmp(argv[i], "--quiet") == 0) g.quiet = true;
    else if (strcmp(argv[i], "--hold") == 0) hold = true;
    else if (strcmp(argv[i], "--help") == 0) {
      fputs("usage: wlinject [--backend kwin|wlr] [--quiet] <commands...> (see the source header)\n", stdout);
      return 0;
    } else die("unknown option %s", argv[i]);
  }
  if (i >= argc && !hold) die("%s", "no commands (try --help)");

  g.display = wl_display_connect(NULL);
  if (!g.display) die("cannot connect to WAYLAND_DISPLAY=%s", getenv("WAYLAND_DISPLAY") ? getenv("WAYLAND_DISPLAY") : "(unset)");
  g.registry = wl_display_get_registry(g.display);
  wl_registry_add_listener(g.registry, &registry_listener, NULL);
  sync_display();
  if (g.xdg_output_mgr)
    for (int k = 0; k < g.n_outputs; k++) {
      g.outputs[k].xdg = zxdg_output_manager_v1_get_xdg_output(g.xdg_output_mgr, g.outputs[k].wl);
      zxdg_output_v1_add_listener(g.outputs[k].xdg, &xdg_output_listener, &g.outputs[k]);
    }
  sync_display();

  if (backend && strcmp(backend, "kwin") == 0) g.use_kwin = true;
  else if (backend && strcmp(backend, "wlr") == 0) g.use_kwin = false;
  else if (backend) die("unknown backend '%s'", backend);
  else g.use_kwin = g.fake != NULL;
  if (g.use_kwin && !g.fake)
    die("%s", "KWin's org_kde_kwin_fake_input is not offered to this client: install.sh must register "
              "wlinject's .desktop file (X-KDE-Wayland-Interfaces=org_kde_kwin_fake_input)");
  if (!g.use_kwin && !g.vptr_mgr && !g.vkbd_mgr) die("%s", "the compositor offers no input-injection protocol");
  if (g.use_kwin) org_kde_kwin_fake_input_authenticate(g.fake, "wlinject", "OST automated UI tests");
  if (!g.quiet) fprintf(stderr, "wlinject: backend %s\n", g.use_kwin ? "kwin fake_input" : "wlr virtual pointer/keyboard");
  if (hold) {
    if (!g.use_kwin) {
      if (g.vptr_mgr) ensure_vptr();
      if (g.vkbd_mgr) ensure_vkbd();
    }
    sync_display();
    printf("holding\n");
    fflush(stdout);
    while (wl_display_dispatch(g.display) >= 0) {
    }
    return 0;
  }

  for (; i < argc; i++) {
    const char *cmd = argv[i];
    if (strcmp(cmd, "move") == 0) {
      double x = atof(need(argc, argv, ++i, cmd)), y = atof(need(argc, argv, ++i, cmd));
      pointer_abs(x, y);
    } else if (strcmp(cmd, "rmove") == 0) {
      double x = atof(need(argc, argv, ++i, cmd)), y = atof(need(argc, argv, ++i, cmd));
      pointer_rel(x, y);
    } else if (strcmp(cmd, "down") == 0 || strcmp(cmd, "up") == 0) {
      // an optional button name; anything else is the next command
      const char *b = (i + 1 < argc && is_button_name(argv[i + 1])) ? argv[++i] : NULL;
      pointer_button(button_code(b), cmd[0] == 'd');
    } else if (strcmp(cmd, "click") == 0) {
      const char *b = NULL;
      int count = 1;
      if (i + 1 < argc && is_button_name(argv[i + 1])) b = argv[++i];
      if (i + 1 < argc && isdigit((unsigned char)argv[i + 1][0])) count = atoi(argv[++i]);
      for (int c = 0; c < count; c++) {
        pointer_button(button_code(b), true);
        sync_display();
        pointer_button(button_code(b), false);
        sync_display();
      }
    } else if (strcmp(cmd, "wheel") == 0) {
      double n = atof(need(argc, argv, ++i, cmd));
      bool h = i + 1 < argc && strcmp(argv[i + 1], "h") == 0;
      if (h) i++;
      pointer_wheel(n, h);
    } else if (strcmp(cmd, "key") == 0) {
      key_combo(need(argc, argv, ++i, cmd));
    } else if (strcmp(cmd, "keydown") == 0 || strcmp(cmd, "keyup") == 0) {
      send_key(key_code(need(argc, argv, ++i, cmd)), cmd[3] == 'd');
    } else if (strcmp(cmd, "type") == 0) {
      type_text(need(argc, argv, ++i, cmd));
    } else if (strcmp(cmd, "sleep") == 0) {
      usleep((useconds_t)(atof(need(argc, argv, ++i, cmd)) * 1000));
    } else if (strcmp(cmd, "stamp") == 0) {
      // an optional label; a command name is the next command, not a label
      const char *label = (i + 1 < argc && !is_command(argv[i + 1])) ? argv[++i] : "-";
      printf("stamp %s %lld %lld\n", label, clock_ns(CLOCK_REALTIME), clock_ns(CLOCK_MONOTONIC));
      fflush(stdout);
    } else if (strcmp(cmd, "outputs") == 0) {
      for (int k = 0; k < g.n_outputs; k++)
        printf("output %s %d %d %d %d\n", g.outputs[k].name[0] ? g.outputs[k].name : "?", g.outputs[k].x, g.outputs[k].y, g.outputs[k].w, g.outputs[k].h);
      fflush(stdout);
    } else {
      die("unknown command '%s'", cmd);
    }
    sync_display();
  }
  if (g.vkbd) zwp_virtual_keyboard_v1_destroy(g.vkbd);
  if (g.vptr) zwlr_virtual_pointer_v1_destroy(g.vptr);
  if (g.fake && g.fake_version >= 5) org_kde_kwin_fake_input_destroy(g.fake);
  wl_display_roundtrip(g.display);
  wl_display_disconnect(g.display);
  return 0;
}
