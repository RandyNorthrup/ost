// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A PDF's pages, drawn in a process of their own (TASK-1284). This
// runs in that process (src/pdf_child.rs) and nowhere else: it reads the
// document through Qt's PDF image plugin (imageformats/libqpdf.so), which is
// what QtQuick.Pdf's PdfPageImage drew with, so OST links no Qt PDF and
// never loads PDFium itself.

#include <QtCore/QBuffer>
#include <QtCore/QByteArray>
#include <QtCore/QFile>
#include <QtGui/QImage>
#include <QtGui/QImageReader>

#include <cstdint>
#include <cstring>
#include <memory>

namespace {
struct Pdf
{
    std::unique_ptr<QIODevice> device;
    QImageReader reader;
};

Pdf *openPdf(std::unique_ptr<QIODevice> device)
{
    auto pdf = std::make_unique<Pdf>();
    pdf->device = std::move(device);
    pdf->reader.setAutoDetectImageFormat(false);
    pdf->reader.setFormat("pdf");
    pdf->reader.setDevice(pdf->device.get());
    return pdf.release();
}
} // namespace

// The document in `data` (copied), or open for reading as `fd` when `data`
// is null; null if it can't be read at all. Never freed: the process ends
// with it.
extern "C" void *ost_pdf_open(int fd, const uint8_t *data, size_t len) noexcept
{
    if (data) {
        auto buffer = std::make_unique<QBuffer>();
        buffer->setData(QByteArray(reinterpret_cast<const char *>(data), static_cast<qsizetype>(len)));
        if (!buffer->open(QIODevice::ReadOnly))
            return nullptr;
        return openPdf(std::move(buffer));
    }
    auto file = std::make_unique<QFile>();
    if (!file->open(fd, QIODevice::ReadOnly))
        return nullptr;
    return openPdf(std::move(file));
}

// How many pages it has: 0 when it can't be read (damaged, a password), or
// when the plugin isn't installed.
extern "C" int ost_pdf_count(void *doc) noexcept
{
    auto *pdf = static_cast<Pdf *>(doc);
    return pdf->reader.canRead() ? pdf->reader.imageCount() : 0;
}

// A page's own size, in points.
extern "C" bool ost_pdf_size(void *doc, int page, int *width, int *height) noexcept
{
    auto *pdf = static_cast<Pdf *>(doc);
    if (!pdf->reader.jumpToImage(page))
        return false;
    const QSize size = pdf->reader.size();
    *width = size.width();
    *height = size.height();
    return size.isValid();
}

// The page ost_pdf_size was last asked about, drawn width x height, as
// premultiplied ARGB32 rows without gaps into `out` (width * height * 4).
extern "C" bool ost_pdf_draw(void *doc, int width, int height, uint8_t *out) noexcept
{
    auto *pdf = static_cast<Pdf *>(doc);
    pdf->reader.setScaledSize(QSize(width, height));
    QImage image = pdf->reader.read();
    if (image.width() != width || image.height() != height)
        return false;
    image.convertTo(QImage::Format_ARGB32_Premultiplied);
    if (image.isNull())
        return false;
    const size_t row = static_cast<size_t>(width) * 4;
    for (int y = 0; y < height; ++y)
        std::memcpy(out + static_cast<size_t>(y) * row, image.constScanLine(y), row);
    return true;
}
