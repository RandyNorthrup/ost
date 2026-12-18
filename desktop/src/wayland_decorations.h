// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Whether the Wayland compositor draws a window's decorations itself
// (TASK-0860), for ost_opaque_surfaces in native.cpp, which turns Qt's own
// decorations (and the alpha channel Qt asks for with them) off only then.
// No Qt here: the answer is wanted before the QGuiApplication exists, and
// desktop/tests can build it alone against a compositor.
#pragma once

#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <dlfcn.h>
#include <initializer_list>

namespace ost_wayland_decorations {

// libwayland-client's wl_message and wl_interface, as wayland-util.h lays
// them out (its stable ABI), for the interfaces asked for here: xdg-shell's
// and xdg-decoration's version 1, the messages up to the last one used.
struct Message
{
    const char *name;
    const char *signature;
    const void **types;
};
struct Interface
{
    const char *name;
    int version;
    int method_count;
    const Message *methods;
    int event_count;
    const Message *events;
};
// (No argument needs its interface named: the new objects' interfaces are
// passed to the calls that make them, and no event carries an object.)
inline const void *no_types[4] = {nullptr, nullptr, nullptr, nullptr};
inline const Message wm_base_requests[] = {{"destroy", "", no_types},
                                           {"create_positioner", "n", no_types},
                                           {"get_xdg_surface", "no", no_types},
                                           {"pong", "u", no_types}};
inline const Message wm_base_events[] = {{"ping", "u", no_types}};
inline const Interface wm_base_interface = {"xdg_wm_base", 1, 4, wm_base_requests, 1, wm_base_events};
inline const Message xdg_surface_requests[] = {{"destroy", "", no_types}, {"get_toplevel", "n", no_types}};
inline const Message xdg_surface_events[] = {{"configure", "u", no_types}};
inline const Interface xdg_surface_interface = {"xdg_surface", 1, 2, xdg_surface_requests, 1, xdg_surface_events};
inline const Message toplevel_requests[] = {{"destroy", "", no_types}};
inline const Message toplevel_events[] = {{"configure", "iia", no_types}, {"close", "", no_types}};
inline const Interface toplevel_interface = {"xdg_toplevel", 1, 1, toplevel_requests, 2, toplevel_events};
inline const Message manager_requests[] = {{"destroy", "", no_types}, {"get_toplevel_decoration", "no", no_types}};
inline const Interface manager_interface = {"zxdg_decoration_manager_v1", 1, 2, manager_requests, 0, nullptr};
inline const Message decoration_requests[]
        = {{"destroy", "", no_types}, {"set_mode", "u", no_types}, {"unset_mode", "", no_types}};
inline const Message decoration_events[] = {{"configure", "u", no_types}};
inline const Interface decoration_interface
        = {"zxdg_toplevel_decoration_v1", 1, 3, decoration_requests, 1, decoration_events};

// xdg-decoration's server-side mode (client-side is 1).
constexpr uint32_t server_side = 2;

struct Probe
{
    uint32_t compositor = 0, wm_base = 0, manager = 0;
    uint32_t mode = 0;
    void *wm = nullptr;
    void (*marshal)(void *, uint32_t, ...) = nullptr;
};
struct RegistryListener
{
    void (*global)(void *, void *, uint32_t, const char *, uint32_t);
    void (*global_remove)(void *, void *, uint32_t);
};
struct OneArgListener
{
    void (*event)(void *, void *, uint32_t);
};

inline const RegistryListener registry_listener {
        [](void *data, void *, uint32_t name, const char *interface, uint32_t) {
            auto *p = static_cast<Probe *>(data);
            if (!interface)
                return;
            if (std::strcmp(interface, "wl_compositor") == 0)
                p->compositor = name;
            else if (std::strcmp(interface, wm_base_interface.name) == 0)
                p->wm_base = name;
            else if (std::strcmp(interface, manager_interface.name) == 0)
                p->manager = name;
        },
        [](void *, void *, uint32_t) {
            // (A global going away changes nothing: the probe is short.)
        },
};
// xdg_wm_base.ping, answered (pong is request 3), as any client must.
inline const OneArgListener ping_listener {
        [](void *data, void *, uint32_t serial) {
            auto *p = static_cast<Probe *>(data);
            p->marshal(p->wm, 3, serial);
        },
};
inline const OneArgListener mode_listener {
        [](void *data, void *, uint32_t mode) { static_cast<Probe *>(data)->mode = mode; },
};

// The decoration mode the compositor picks for a window, asked as Qt 6.10
// asks for each of its windows (qwaylandxdgshell.cpp: a decoration object,
// then unset_mode, so the compositor chooses): a toplevel of our own on a
// connection of our own (to WAYLAND_DISPLAY), its first commit (no buffer,
// so it's never shown), then the compositor's configure. 0 when it can't be
// asked: off Wayland, an inherited connection (WAYLAND_SOCKET is Qt's to
// take; connecting would use it up), no xdg-decoration (GNOME's Mutter), or
// no answer.
inline uint32_t mode_the_compositor_picks()
{
    const char *socket = std::getenv("WAYLAND_SOCKET");
    const char *name = std::getenv("WAYLAND_DISPLAY");
    if ((socket && *socket) || !name || !*name)
        return 0;
    const char *qpa = std::getenv("QT_QPA_PLATFORM");
    if (qpa && *qpa && std::strncmp(qpa, "wayland", 7) != 0)
        return 0;
    void *lib = dlopen("libwayland-client.so.0", RTLD_NOW);
    if (!lib)
        return 0;
    auto connect = reinterpret_cast<void *(*)(const char *)>(dlsym(lib, "wl_display_connect"));
    auto disconnect = reinterpret_cast<void (*)(void *)>(dlsym(lib, "wl_display_disconnect"));
    auto roundtrip = reinterpret_cast<int (*)(void *)>(dlsym(lib, "wl_display_roundtrip"));
    auto flush = reinterpret_cast<int (*)(void *)>(dlsym(lib, "wl_display_flush"));
    auto construct = reinterpret_cast<void *(*)(void *, uint32_t, const void *, ...)>(
            dlsym(lib, "wl_proxy_marshal_constructor"));
    auto bind = reinterpret_cast<void *(*)(void *, uint32_t, const void *, uint32_t, ...)>(
            dlsym(lib, "wl_proxy_marshal_constructor_versioned"));
    auto marshal = reinterpret_cast<void (*)(void *, uint32_t, ...)>(dlsym(lib, "wl_proxy_marshal"));
    auto add_listener = reinterpret_cast<int (*)(void *, void (**)(void), void *)>(dlsym(lib, "wl_proxy_add_listener"));
    auto destroy = reinterpret_cast<void (*)(void *)>(dlsym(lib, "wl_proxy_destroy"));
    const auto *registry_interface = static_cast<const Interface *>(dlsym(lib, "wl_registry_interface"));
    const auto *compositor_interface = static_cast<const Interface *>(dlsym(lib, "wl_compositor_interface"));
    const auto *surface_interface = static_cast<const Interface *>(dlsym(lib, "wl_surface_interface"));
    if (!connect || !disconnect || !roundtrip || !flush || !construct || !bind || !marshal || !add_listener || !destroy
        || !registry_interface || !compositor_interface || !surface_interface)
        return 0;
    void *display = connect(nullptr);
    if (!display)
        return 0;
    const auto listen = [&](void *proxy, const void *listener, Probe *p) {
        add_listener(proxy, reinterpret_cast<void (**)(void)>(const_cast<void *>(listener)), p);
    };
    Probe p;
    p.marshal = marshal;
    // wl_display.get_registry is request 1; wl_registry.bind is request 0:
    // (name, interface name, version, new_id).
    void *registry = construct(display, 1, registry_interface, nullptr);
    if (registry) {
        listen(registry, &registry_listener, &p);
        roundtrip(display);
    }
    void *compositor = nullptr, *manager = nullptr, *surface = nullptr, *xdg_surface = nullptr, *toplevel = nullptr,
         *decoration = nullptr;
    if (registry && p.compositor && p.wm_base && p.manager) {
        compositor = bind(registry, 0, compositor_interface, 1, p.compositor, compositor_interface->name, 1, nullptr);
        p.wm = bind(registry, 0, &wm_base_interface, 1, p.wm_base, wm_base_interface.name, 1, nullptr);
        manager = bind(registry, 0, &manager_interface, 1, p.manager, manager_interface.name, 1, nullptr);
    }
    if (compositor && p.wm && manager) {
        listen(p.wm, &ping_listener, &p);
        // wl_compositor.create_surface (0), xdg_wm_base.get_xdg_surface (2),
        // xdg_surface.get_toplevel (1), get_toplevel_decoration (1): the
        // decoration before the first commit, as the protocol wants.
        surface = construct(compositor, 0, surface_interface, nullptr);
        xdg_surface = surface ? construct(p.wm, 2, &xdg_surface_interface, nullptr, surface) : nullptr;
        toplevel = xdg_surface ? construct(xdg_surface, 1, &toplevel_interface, nullptr) : nullptr;
        decoration = toplevel ? construct(manager, 1, &decoration_interface, nullptr, toplevel) : nullptr;
    }
    if (decoration) {
        listen(decoration, &mode_listener, &p);
        marshal(decoration, 2); // unset_mode
        marshal(surface, 6);    // wl_surface.commit
        // (Its answer comes with the first configure: two roundtrips at most.)
        for (int i = 0; i < 2 && !p.mode; i++)
            if (roundtrip(display) < 0)
                break;
    }
    // Each one's destroy request (0), the decoration before its toplevel,
    // the toplevel before its xdg_surface, all before the wm_base.
    for (void *proxy : {decoration, toplevel, xdg_surface, surface, manager, p.wm}) {
        if (proxy) {
            marshal(proxy, 0);
            destroy(proxy);
        }
    }
    if (compositor)
        destroy(compositor);
    if (registry)
        destroy(registry);
    flush(display);
    disconnect(display);
    return p.mode;
}

// True when the compositor draws Qt's windows' decorations itself
// (server-side: KWin, sway, labwc as configured by default); false where it
// leaves them to the client (labwc set to client, GNOME, any compositor
// without xdg-decoration) or can't be asked.
inline bool compositor_decorates_windows()
{
    return mode_the_compositor_picks() == server_side;
}

} // namespace ost_wayland_decorations
