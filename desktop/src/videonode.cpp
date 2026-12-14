// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The scene-graph side of video_item.rs's VideoFrame: each new video frame
// goes to the GPU as a texture, and one shader draws it scaled and cropped
// (or fitted, with letterbox bars) with rounded corners, so nothing is
// scaled or clipped on the CPU. Called from the item's updatePaintNode, on
// the render thread while the GUI thread waits.
//
// Decoded and captured frames come as 4:2:0 YUV packed in one buffer
// (calling::frames' Yuv), uploaded as they are (1.5 bytes a pixel, plus an
// alpha plane for a presenter's cut-out camera) as an RGBA8 texture four
// bytes a texel: the shader samples the planes and converts the colours.
// (Qt Quick's own textures are RGBA8, so one-channel textures aren't to be
// had without Qt's semi-private QRhi headers.) Other frames are RGBA.
//
// Without an RHI backend (Qt Quick's software renderer) custom shaders
// don't run: the frame is drawn with the renderer's own image and
// rectangle nodes instead, the same picture without the rounded corners.

#include <QtGui/QColor>
#include <QtGui/QImage>
#include <QtGui/QMatrix4x4>
#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickWindow>
#include <QtQuick/QSGGeometryNode>
#include <QtQuick/QSGImageNode>
#include <QtQuick/QSGMaterial>
#include <QtQuick/QSGMaterialShader>
#include <QtQuick/QSGRectangleNode>
#include <QtQuick/QSGRendererInterface>
#include <QtQuick/QSGTexture>

#include <cmath>
#include <cstring>
#include <memory>

// video_item.rs: lets go of a frame's pixels (handed over with them).
extern "C" void ost_video_frame_release(void *frame) noexcept;

namespace {

// Teams' presenting stage bars (#1F1F1F).
constexpr float kBar = float(0x1f) / 255.0f;

class VideoMaterial : public QSGMaterial
{
public:
    VideoMaterial() { setFlag(Blending); }

    QSGMaterialType *type() const override
    {
        static QSGMaterialType t;
        return &t;
    }
    QSGMaterialShader *createShader(QSGRendererInterface::RenderMode) const override;
    int compare(const QSGMaterial *other) const override
    {
        // Each tile has its own texture: never batched together.
        return this == other ? 0 : (this < other ? -1 : 1);
    }

    std::unique_ptr<QSGTexture> texture;
    // The whole picture in item coordinates (past the item's edges when
    // cropped), the bars' colour (premultiplied; clear for none), the
    // item's size and its corner radius.
    float picture[4] = {0, 0, 0, 0};
    float bars[4] = {0, 0, 0, 0};
    float size[2] = {0, 0};
    float radius = 0;
    // The texture: RGBA (0), or packed YUV (1) with alpha (2), its
    // picture's (width, height, bytes a row, rows).
    float mode = 0;
    float planes[4] = {0, 0, 0, 0};
};

// shaders/video_frame.vert and .frag; their uniform block, std140:
// qt_Matrix (0), picture (64), bars (80), size (96), radius (104),
// qt_Opacity (108), planes (112), mode (128).
class VideoShader : public QSGMaterialShader
{
public:
    VideoShader()
    {
        setShaderFileName(VertexStage, QStringLiteral(":/qt/qml/com/ost/desktop/shaders/video_frame.vert.qsb"));
        setShaderFileName(FragmentStage, QStringLiteral(":/qt/qml/com/ost/desktop/shaders/video_frame.frag.qsb"));
    }

    bool updateUniformData(RenderState &state, QSGMaterial *newMaterial, QSGMaterial *) override
    {
        QByteArray *buf = state.uniformData();
        if (buf->size() < 132)
            return false;
        char *d = buf->data();
        const auto *m = static_cast<VideoMaterial *>(newMaterial);
        if (state.isMatrixDirty()) {
            const QMatrix4x4 mx = state.combinedMatrix();
            std::memcpy(d, mx.constData(), 64);
        }
        std::memcpy(d + 64, m->picture, 16);
        std::memcpy(d + 80, m->bars, 16);
        std::memcpy(d + 96, m->size, 8);
        std::memcpy(d + 104, &m->radius, 4);
        std::memcpy(d + 112, m->planes, 16);
        std::memcpy(d + 128, &m->mode, 4);
        if (state.isOpacityDirty()) {
            const float o = state.opacity();
            std::memcpy(d + 108, &o, 4);
        }
        return true;
    }

    void updateSampledImage(RenderState &state, int binding, QSGTexture **texture, QSGMaterial *newMaterial,
                            QSGMaterial *) override
    {
        if (binding != 1)
            return;
        auto *m = static_cast<VideoMaterial *>(newMaterial);
        if (m->texture)
            m->texture->commitTextureOperations(state.rhi(), state.resourceUpdateBatch());
        *texture = m->texture.get();
    }
};

QSGMaterialShader *VideoMaterial::createShader(QSGRendererInterface::RenderMode) const
{
    return new VideoShader;
}

// The software renderer's node: the bars under the picture.
class SoftwareVideoNode : public QSGNode
{
public:
    SoftwareVideoNode(QQuickWindow *win)
        : bars(win->createRectangleNode())
        , image(win->createImageNode())
    {
        bars->setColor(QColor(0x1f, 0x1f, 0x1f));
        image->setOwnsTexture(true);
        image->setFiltering(QSGTexture::Linear);
        appendChildNode(bars);
        appendChildNode(image);
    }
    QSGRectangleNode *bars;
    QSGImageNode *image;
};

} // namespace

// Update (or make, or drop) VideoFrame `item`'s node for frame `frame`
// (`pixels`, null for no frame: with `mode` 0 fw x fh RGBA8888,
// unpremultiplied; 1 and 2 an fw x fh packed YUV picture, `stride` bytes a
// row and `rows` rows, with an alpha plane for 2, RHI only). The frame is
// this function's to release. `fresh`: the frame is one the node hasn't
// shown yet, so it's uploaded; otherwise only the geometry follows the item.
extern "C" void *ost_video_update_node(void *itemPtr, void *oldPtr, const unsigned char *pixels, void *frame, int fw,
                                       int fh, int mode, int stride, int rows, bool fresh, bool fit, double radius,
                                       bool letterbox) noexcept
{
    auto *item = static_cast<QQuickItem *>(itemPtr);
    auto *old = static_cast<QSGNode *>(oldPtr);
    QQuickWindow *win = item ? item->window() : nullptr;
    const double w = item ? item->width() : 0, h = item ? item->height() : 0;
    const bool rhi = win && QSGRendererInterface::isApiRhiBased(win->rendererInterface()->graphicsApi());
    const bool yuv = mode == 1 || mode == 2;
    // The rows a packed picture needs, counted in 64 bits so a huge height
    // can't wrap around.
    const qint64 packedRows = qint64(fh) + (qint64(fh) + 1) / 2 + (mode == 2 ? qint64(fh) : 0);
    const bool packedOk = !yuv || (rhi && stride >= fw && stride % 4 == 0 && qint64(rows) >= packedRows);
    if (!frame || !pixels || !win || w <= 0 || h <= 0 || fw <= 0 || fh <= 0 || mode < 0 || mode > 2 || !packedOk) {
        if (frame)
            ost_video_frame_release(frame);
        delete old;
        return nullptr;
    }
    // Fill and crop (cameras) or fit inside (shared screens), centred and
    // on whole pixels.
    const double sx = w / fw, sy = h / fh;
    const double scale = fit ? std::min(sx, sy) : std::max(sx, sy);
    const double dw = std::round(fw * scale), dh = std::round(fh * scale);
    const QRectF picture(std::round((w - dw) / 2), std::round((h - dh) / 2), dw, dh);
    const bool bars = fit && letterbox;

    if (!rhi) {
        auto *node = static_cast<SoftwareVideoNode *>(old);
        if (!node) {
            node = new SoftwareVideoNode(win);
            fresh = true;
        }
        if (fresh || !node->image->texture()) {
            // Copied into the renderer's own pixmap, so the frame goes
            // with the image.
            const QImage image(pixels, fw, fh, qsizetype(fw) * 4, QImage::Format_RGBA8888, ost_video_frame_release,
                               frame);
            // A null image never calls its cleanup, so the frame is
            // released here; without a texture there is nothing to draw
            // (the image's cleanup releases the frame as it goes).
            if (image.isNull()) {
                ost_video_frame_release(frame);
                delete node;
                return nullptr;
            }
            QSGTexture *texture = win->createTextureFromImage(image);
            if (!texture) {
                delete node;
                return nullptr;
            }
            node->image->setTexture(texture);
        } else {
            ost_video_frame_release(frame);
        }
        node->bars->setRect(bars ? QRectF(0, 0, w, h) : QRectF());
        // The part of the picture inside the item, and where in the frame
        // that is.
        const QRectF shown = picture.intersected(QRectF(0, 0, w, h));
        node->image->setRect(shown);
        node->image->setSourceRect(QRectF((shown.x() - picture.x()) / scale, (shown.y() - picture.y()) / scale,
                                          shown.width() / scale, shown.height() / scale));
        return node;
    }

    auto *node = static_cast<QSGGeometryNode *>(old);
    VideoMaterial *material;
    if (!node) {
        node = new QSGGeometryNode;
        auto *geometry = new QSGGeometry(QSGGeometry::defaultAttributes_TexturedPoint2D(), 4);
        geometry->setDrawingMode(QSGGeometry::DrawTriangleStrip);
        node->setGeometry(geometry);
        node->setFlag(QSGNode::OwnsGeometry);
        material = new VideoMaterial;
        node->setMaterial(material);
        node->setFlag(QSGNode::OwnsMaterial);
        fresh = true;
    } else {
        material = static_cast<VideoMaterial *>(node->material());
    }
    if (fresh || !material->texture) {
        // Labelled premultiplied so the pixels reach the texture as they
        // are (the shader premultiplies, or converts YUV); the texture
        // holds the frame until it is uploaded, at this frame's render.
        const QImage image = yuv ? QImage(pixels, stride / 4, rows, qsizetype(stride),
                                          QImage::Format_RGBA8888_Premultiplied, ost_video_frame_release, frame)
                                 : QImage(pixels, fw, fh, qsizetype(fw) * 4, QImage::Format_RGBA8888_Premultiplied,
                                          ost_video_frame_release, frame);
        // A null image never calls its cleanup, so the frame is released
        // here; without a texture there is nothing to draw (the image's
        // cleanup releases the frame as it goes).
        if (image.isNull()) {
            ost_video_frame_release(frame);
            delete node;
            return nullptr;
        }
        material->texture.reset(win->createTextureFromImage(image));
        if (!material->texture) {
            delete node;
            return nullptr;
        }
        // The shader filters the YUV planes itself, from whole texels.
        material->texture->setFiltering(yuv ? QSGTexture::Nearest : QSGTexture::Linear);
        material->texture->setHorizontalWrapMode(QSGTexture::ClampToEdge);
        material->texture->setVerticalWrapMode(QSGTexture::ClampToEdge);
        material->mode = float(mode);
        const float planes[4] = {float(fw), float(fh), float(yuv ? stride : 0), float(yuv ? rows : 0)};
        std::memcpy(material->planes, planes, sizeof planes);
    } else {
        ost_video_frame_release(frame);
    }
    // Each corner's second attribute is its place in the item.
    QSGGeometry::updateTexturedRectGeometry(node->geometry(), QRectF(0, 0, w, h), QRectF(0, 0, w, h));
    const float p[4] = {float(picture.x()), float(picture.y()), float(picture.width()), float(picture.height())};
    std::memcpy(material->picture, p, sizeof p);
    const float b[4] = {bars ? kBar : 0, bars ? kBar : 0, bars ? kBar : 0, bars ? 1.0f : 0};
    std::memcpy(material->bars, b, sizeof b);
    material->size[0] = float(w);
    material->size[1] = float(h);
    material->radius = float(std::max(0.0, std::min(radius, std::min(w, h) / 2)));
    node->markDirty(QSGNode::DirtyGeometry | QSGNode::DirtyMaterial);
    return node;
}

// Whether `item` is drawn by an RHI backend (the GPU), which converts YUV
// frames; the software renderer needs RGBA.
extern "C" bool ost_video_item_rhi(void *itemPtr) noexcept
{
    auto *item = static_cast<QQuickItem *>(itemPtr);
    QQuickWindow *win = item ? item->window() : nullptr;
    return win && QSGRendererInterface::isApiRhiBased(win->rendererInterface()->graphicsApi());
}

// The item draws (QQuickItem's ItemHasContents).
extern "C" void ost_video_item_init(void *itemPtr) noexcept
{
    if (auto *item = static_cast<QQuickItem *>(itemPtr))
        item->setFlag(QQuickItem::ItemHasContents, true);
}
