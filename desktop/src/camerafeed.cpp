// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// CameraFeed's pictures (src/camera_feed.rs) for Qt: handed to a QML
// video sink, and saved as a photo.
#include <QtCore/QObject>
#include <QtCore/QString>
#include <QtGui/QImage>
#include <QtMultimedia/QVideoFrame>
#include <QtMultimedia/QVideoFrameFormat>
#include <QtMultimedia/QVideoSink>

#include <algorithm>
#include <cstring>

extern "C" bool ost_camera_feed_show(void *sink, const unsigned char *rgba, int width, int height) noexcept
{
    auto *s = qobject_cast<QVideoSink *>(static_cast<QObject *>(sink));
    if (!s)
        return false;
    if (!rgba || width <= 0 || height <= 0) {
        s->setVideoFrame(QVideoFrame());
        return true;
    }
    // (copy(): the frame keeps its own pixels.)
    const QImage image = QImage(rgba, width, height, qsizetype(width) * 4, QImage::Format_RGBA8888).copy();
    s->setVideoFrame(QVideoFrame(image));
    return true;
}

// A 4:2:0 picture as calling::frames packs it (src/calling/frames.rs,
// Yuv: `stride`-byte rows of luma, then rows each holding a U row and,
// from stride / 2, a V row), handed over as YUV420P: Qt Multimedia
// converts its colours (BT.601, limited range) as it draws.
extern "C" bool ost_camera_feed_show_yuv(void *sink, const unsigned char *data, int stride, int width,
                                         int height) noexcept
{
    auto *s = qobject_cast<QVideoSink *>(static_cast<QObject *>(sink));
    if (!s || !data || width <= 0 || height <= 0 || stride < width)
        return false;
    QVideoFrameFormat format(QSize(width, height), QVideoFrameFormat::Format_YUV420P);
    format.setColorSpace(QVideoFrameFormat::ColorSpace_BT601);
    format.setColorRange(QVideoFrameFormat::ColorRange_Video);
    QVideoFrame frame(format);
    if (!frame.map(QVideoFrame::WriteOnly))
        return false;
    const int cw = (width + 1) / 2, ch = (height + 1) / 2;
    // Each plane row by row (Qt's rows may be padded): the chroma planes
    // are ceil(w / 2) x ceil(h / 2), as in frames.rs.
    auto copy = [&](int plane, const unsigned char *from, int w, int h) {
        unsigned char *to = frame.bits(plane);
        const int line = frame.bytesPerLine(plane);
        if (!to || line <= 0)
            return;
        const int n = std::min(w, line);
        const qsizetype rows = std::min<qsizetype>(h, frame.mappedBytes(plane) / line);
        for (qsizetype y = 0; y < rows; ++y)
            std::memcpy(to + y * line, from + y * stride, size_t(n));
    };
    const unsigned char *chroma = data + qsizetype(stride) * height;
    copy(0, data, width, height);
    copy(1, chroma, cw, ch);
    copy(2, chroma + stride / 2, cw, ch);
    frame.unmap();
    s->setVideoFrame(frame);
    return true;
}

extern "C" bool ost_camera_feed_save(const unsigned char *rgba, int width, int height, const char *path) noexcept
{
    if (!rgba || width <= 0 || height <= 0 || !path)
        return false;
    const QImage image(rgba, width, height, qsizetype(width) * 4, QImage::Format_RGBA8888);
    return image.convertToFormat(QImage::Format_RGB888).save(QString::fromUtf8(path), "JPG", 92);
}
