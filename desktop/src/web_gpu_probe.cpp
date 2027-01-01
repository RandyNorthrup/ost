// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Can this display's graphics driver hand a picture over as a dma_buf, as Qt
// WebEngine needs it to (TASK-0970; what it is for: src/web_gpu.rs)?
//
// Only ever called in a child process of its own (web_gpu.rs forks it): a
// driver may crash or hang in here, and what it opens (displays, libraries,
// contexts) goes with the child, so nothing is closed one by one.
//
// EGL, GLX, X11 and Wayland are opened by name: OST links none of them
// itself, their headers aren't among its build's packages, and a machine
// without one of them gets "can't tell". The few types and numbers below are
// their public, frozen ones.
#include <QtCore/QByteArray>
#include <QtCore/QDir>
#include <QtCore/QtVersion>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <dlfcn.h>
#include <fcntl.h>
#include <unistd.h>

namespace {

// A function of `library`, by its type.
template<typename F>
F symbol(void *library, const char *name)
{
    return library ? reinterpret_cast<F>(dlsym(library, name)) : nullptr;
}

void *open(const char *name)
{
    return dlopen(name, RTLD_NOW | RTLD_LOCAL);
}

// Whether the space-separated `list` has `name` as a whole word.
bool has(const char *list, const char *name)
{
    return list && QByteArray(list).split(' ').contains(name);
}

// The answer, one `key=value` a line; a value is one line.
class Answer
{
public:
    void add(const char *key, const QByteArray &value)
    {
        QByteArray line = value;
        line.replace('\n', ' ');
        m_text += QByteArray(key) + '=' + line + '\n';
    }
    void add(const char *key, bool yes) { add(key, QByteArray(yes ? "1" : "0")); }
    // Written at once, so an answer is whole or not there.
    void send(int fd) const
    {
        if (write(fd, m_text.constData(), size_t(m_text.size())) < 0)
            _exit(1);
    }

private:
    QByteArray m_text;
};

// Whether Mesa's GBM takes the DRM device `fd`.
bool gbmTakes(int fd)
{
    using Create = void *(*)(int);
    static auto create = symbol<Create>(open("libgbm.so.1"), "gbm_create_device");
    return fd >= 0 && create && create(fd);
}

// Whether any render node here opens and works with GBM.
bool gbmOnARenderNode()
{
    const QDir dri(QStringLiteral("/dev/dri"));
    const QStringList nodes = dri.entryList({QStringLiteral("renderD*")}, QDir::System);
    for (const QString &node : nodes)
        if (gbmTakes(::open(dri.filePath(node).toLocal8Bit().constData(), O_RDWR | O_CLOEXEC)))
            return true;
    return false;
}

// --- GLX ---------------------------------------------------------------

struct XcbCookie
{
    unsigned int sequence;
};
struct XcbExtensionReply
{
    uint8_t responseType, pad;
    uint16_t sequence;
    uint32_t length;
    uint8_t present, majorOpcode, firstEvent, firstError;
};
struct XcbScreenIterator
{
    const uint32_t *data; // a screen, which starts with its root window
    int rem, index;
};
struct XcbDri3OpenReply
{
    uint8_t responseType, nfd;
    uint16_t sequence;
    uint32_t length;
    uint8_t pad[24];
};

// The DRM device the X server gives its clients (DRI3's Open), -1 for none:
// where Qt WebEngine gets its GBM device under GLX, and has no other way.
// `connected`: whether there is an X server at all.
int dri3Device(bool *connected)
{
    *connected = false;
    void *xcb = open("libxcb.so.1");
    void *dri3 = open("libxcb-dri3.so.0");
    auto connect = symbol<void *(*)(const char *, int *)>(xcb, "xcb_connect");
    auto failed = symbol<int (*)(void *)>(xcb, "xcb_connection_has_error");
    auto extension = symbol<const XcbExtensionReply *(*)(void *, void *)>(xcb, "xcb_get_extension_data");
    auto setup = symbol<const void *(*)(void *)>(xcb, "xcb_get_setup");
    auto roots = symbol<XcbScreenIterator (*)(const void *)>(xcb, "xcb_setup_roots_iterator");
    if (!connect || !failed || !extension || !setup || !roots)
        return -1;
    void *c = connect(nullptr, nullptr);
    if (failed(c))
        return -1;
    *connected = true;
    void *id = symbol<void *>(dri3, "xcb_dri3_id");
    auto ask = symbol<XcbCookie (*)(void *, uint32_t, uint32_t)>(dri3, "xcb_dri3_open");
    auto reply = symbol<XcbDri3OpenReply *(*)(void *, XcbCookie, void **)>(dri3, "xcb_dri3_open_reply");
    auto fds = symbol<int *(*)(void *, XcbDri3OpenReply *)>(dri3, "xcb_dri3_open_reply_fds");
    if (!id || !ask || !reply || !fds)
        return -1;
    const XcbExtensionReply *there = extension(c, id);
    const XcbScreenIterator screen = roots(setup(c));
    if (!there || !there->present || screen.rem < 1)
        return -1;
    XcbDri3OpenReply *r = reply(c, ask(c, *screen.data, 0), nullptr);
    return r && r->nfd == 1 ? fds(c, r)[0] : -1;
}

// Xlib ends the program on an error, through exit(): not through OST's own
// exit handlers, in a copy of it.
int xError(void *, void *)
{
    return 0;
}
int xGone(void *)
{
    _exit(1);
}

void *openX()
{
    void *x11 = open("libX11.so.6");
    using Handler = void *(*)(void *);
    if (auto onError = symbol<Handler>(x11, "XSetErrorHandler"))
        onError(reinterpret_cast<void *>(xError));
    if (auto onGone = symbol<Handler>(x11, "XSetIOErrorHandler"))
        onGone(reinterpret_cast<void *>(xGone));
    auto display = symbol<void *(*)(const char *)>(x11, "XOpenDisplay");
    return display ? display(nullptr) : nullptr;
}

// `named`: the driver's name too where the X server's answer would do.
void askGlx(bool named, Answer &answer)
{
    bool connected = false;
    const bool shares = dri3Device(&connected) >= 0;
    if (!connected)
        return answer.add("error", QByteArray("no X server"));
    // The X server hands the device over: as good as it gets without a
    // window, and Mesa needn't be loaded for it (that is what costs time).
    answer.add("imports", shares);
    answer.add("gbm", shares);
    answer.add("exports", shares);
    if (shares && !named)
        return;
    void *display = openX();
    void *glx = open("libGLX.so.0");
    if (!glx)
        glx = open("libGL.so.1");
    auto extensions = symbol<const char *(*)(void *, int)>(glx, "glXQueryExtensionsString");
    auto client = symbol<const char *(*)(void *, int)>(glx, "glXGetClientString");
    auto address = symbol<void *(*)(const char *)>(glx, "glXGetProcAddressARB");
    if (!display || !extensions || !client || !address)
        return answer.add("error", QByteArray("no GLX"));
    // (Who the driver is, without a window or a context.)
    const int glxVendor = 1, vendorId = 0x8183, deviceId = 0x8184;
    answer.add("vendor", QByteArray(client(display, glxVendor)));
    if (!has(extensions(display, 0), "GLX_MESA_query_renderer"))
        return;
    auto renderer = reinterpret_cast<const char *(*)(void *, int, int, int)>(address("glXQueryRendererStringMESA"));
    if (!renderer)
        return;
    answer.add("vendor", QByteArray(renderer(display, 0, 0, vendorId)));
    answer.add("renderer", QByteArray(renderer(display, 0, 0, deviceId)));
}

// --- EGL ---------------------------------------------------------------

void askEgl(bool wayland, Answer &answer)
{
    void *native = nullptr;
    if (wayland) {
        auto connect = symbol<void *(*)(const char *)>(open("libwayland-client.so.0"), "wl_display_connect");
        native = connect ? connect(nullptr) : nullptr;
    } else {
        native = openX();
    }
    if (!native)
        return answer.add("error", QByteArray(wayland ? "no Wayland display" : "no X server"));

    void *egl = open("libEGL.so.1");
    auto address = symbol<void *(*)(const char *)>(egl, "eglGetProcAddress");
    auto initialize = symbol<unsigned (*)(void *, int *, int *)>(egl, "eglInitialize");
    auto query = symbol<const char *(*)(void *, int)>(egl, "eglQueryString");
    auto bindApi = symbol<unsigned (*)(unsigned)>(egl, "eglBindAPI");
    auto chooseConfig = symbol<unsigned (*)(void *, const int *, void **, int, int *)>(egl, "eglChooseConfig");
    auto createContext = symbol<void *(*)(void *, void *, void *, const int *)>(egl, "eglCreateContext");
    auto makeCurrent = symbol<unsigned (*)(void *, void *, void *, void *)>(egl, "eglMakeCurrent");
    if (!address || !initialize || !query || !bindApi || !chooseConfig || !createContext || !makeCurrent)
        return answer.add("error", QByteArray("no EGL"));
    auto platformDisplay
            = reinterpret_cast<void *(*)(unsigned, void *, const int *)>(address("eglGetPlatformDisplayEXT"));
    const unsigned waylandPlatform = 0x31D8, x11Platform = 0x31D5;
    void *display
            = platformDisplay ? platformDisplay(wayland ? waylandPlatform : x11Platform, native, nullptr) : nullptr;
    if (!display || !initialize(display, nullptr, nullptr))
        return answer.add("error", QByteArray("no EGL display"));

    // As Qt WebEngine asks (EGLHelper, src/core/ozone/egl_helper.cpp).
    const int eglExtensions = 0x3055;
    const char *extensions = query(display, eglExtensions);
    const bool imports = has(extensions, "EGL_EXT_image_dma_buf_import");
    const bool names = has(extensions, "EGL_MESA_image_dma_buf_export");
    answer.add("imports", imports);

    // A context with no surface, for the driver's name and a texture.
    const int openGlEs2 = 0x0004, renderableType = 0x3040, surfaceType = 0x3033, none = 0x3038;
    const int configWanted[] = {renderableType, openGlEs2, surfaceType, 0, none};
    const unsigned openGlEsApi = 0x30A0;
    const int contextWanted[] = {0x3098 /* EGL_CONTEXT_CLIENT_VERSION */, 2, none};
    void *config = nullptr;
    int configs = 0;
    bindApi(openGlEsApi);
    chooseConfig(display, configWanted, &config, 1, &configs);
    void *context = configs > 0 ? createContext(display, config, nullptr, contextWanted) : nullptr;
    if (!context || !makeCurrent(display, nullptr, nullptr, context))
        return answer.add("error", QByteArray("no OpenGL context"));
    auto getString = reinterpret_cast<const char *(*)(unsigned)>(address("glGetString"));
    const unsigned glVendor = 0x1F00, glRenderer = 0x1F01;
    if (getString) {
        answer.add("vendor", QByteArray(getString(glVendor)));
        answer.add("renderer", QByteArray(getString(glRenderer)));
    }

    // One small texture, exported: an extension that is there may still fail.
    bool exports = false;
    auto genTextures = reinterpret_cast<void (*)(int, unsigned *)>(address("glGenTextures"));
    auto bindTexture = reinterpret_cast<void (*)(unsigned, unsigned)>(address("glBindTexture"));
    auto texImage = reinterpret_cast<void (*)(unsigned, int, int, int, int, int, unsigned, unsigned, const void *)>(
            address("glTexImage2D"));
    // (EGL hands a texture's number over as a pointer; here it stays a number
    // of a pointer's size.)
    auto createImage = reinterpret_cast<void *(*)(void *, void *, unsigned, uintptr_t, const int *)>(
            address("eglCreateImageKHR"));
    auto exportImage
            = reinterpret_cast<unsigned (*)(void *, void *, int *, int *, int *)>(address("eglExportDMABUFImageMESA"));
    if (names && genTextures && bindTexture && texImage && createImage && exportImage) {
        const unsigned texture2D = 0x0DE1, rgba = 0x1908, unsignedByte = 0x1401, eglTexture2D = 0x30B1;
        unsigned texture = 0;
        genTextures(1, &texture);
        bindTexture(texture2D, texture);
        texImage(texture2D, 0, int(rgba), 2, 2, 0, rgba, unsignedByte, nullptr);
        void *image = createImage(display, context, eglTexture2D, texture, nullptr);
        // (One for each plane a driver may have.)
        int fds[4] = {-1, -1, -1, -1}, strides[4] = {}, offsets[4] = {};
        exports = image && exportImage(display, image, fds, strides, offsets) && fds[0] >= 0;
    }
    answer.add("exports", exports);
    answer.add("gbm", exports || (imports && gbmOnARenderNode()));
}

} // namespace

// Writes the answer to `fd`. `way`: how Qt will draw (web_gpu.rs's Way): 0
// EGL on Wayland, 1 GLX, 2 EGL on X11, 3 GLX with the driver's name.
extern "C" void ost_web_gpu_probe(int way, int fd) noexcept
{
    Answer answer;
    // (Qt WebEngine's own version isn't known before it is loaded; it comes
    // with its Qt.)
    answer.add("qt", QByteArray(qVersion()));
    if (way == 1 || way == 3)
        askGlx(way == 3, answer);
    else
        askEgl(way == 0, answer);
    answer.send(fd);
}
