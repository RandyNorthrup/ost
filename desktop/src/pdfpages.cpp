// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A PDF's pages, drawn in a process of their own (TASK-1284). The first half
// runs in that process (src/pdf_child.rs) and nowhere else: it reads the
// document through Qt's PDF image plugin (imageformats/libqpdf.so), which is
// what QtQuick.Pdf's PdfPageImage drew with, so OST links no Qt PDF and
// never loads PDFium itself. The second half gives OST's window the pictures.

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

// ---------------------------------------------------------------- in OST

#include <QtCore/QMutex>
#include <QtCore/QMutexLocker>
#include <QtQml/QQmlEngine>
#include <QtQuick/QQuickAsyncImageProvider>
#include <QtQuick/QQuickImageResponse>
#include <QtQuick/QQuickTextureFactory>

#include <atomic>

namespace {
class PdfPageResponse;

// What a document's worker thread (src/pdf_pages.rs) holds of a response.
// Qt deletes the response when it likes (the page scrolled away, OST quits),
// so the way back to it is taken away then, under the lock.
struct Waiting
{
    QMutex lock;
    PdfPageResponse *response = nullptr;
    QImage image;
    std::atomic<bool> wanted = true;
};

class PdfPageResponse : public QQuickImageResponse
{
public:
    PdfPageResponse()
        : m_waiting(std::make_shared<Waiting>())
    {
        m_waiting->response = this;
    }
    ~PdfPageResponse() override
    {
        m_waiting->wanted = false;
        const QMutexLocker held(&m_waiting->lock);
        m_waiting->response = nullptr;
    }
    PdfPageResponse(const PdfPageResponse &) = delete;
    PdfPageResponse &operator=(const PdfPageResponse &) = delete;
    PdfPageResponse(PdfPageResponse &&) = delete;
    PdfPageResponse &operator=(PdfPageResponse &&) = delete;

    std::shared_ptr<Waiting> waiting() const { return m_waiting; }

    QQuickTextureFactory *textureFactory() const override
    {
        const QMutexLocker held(&m_waiting->lock);
        return m_waiting->image.isNull() ? nullptr : QQuickTextureFactory::textureFactoryForImage(m_waiting->image);
    }
    QString errorString() const override
    {
        const QMutexLocker held(&m_waiting->lock);
        return m_waiting->image.isNull() ? QStringLiteral("the page can't be drawn") : QString();
    }
    // (finished() follows all the same, from ost_pdf_finish.)
    void cancel() override { m_waiting->wanted = false; }

private:
    std::shared_ptr<Waiting> m_waiting;
};
} // namespace

extern "C" bool ost_pdf_wanted(const void *waiting) noexcept
{
    return (*static_cast<const std::shared_ptr<Waiting> *>(waiting))->wanted;
}

extern "C" void ost_pdf_picture(const void *waiting, int width, int height, const uint8_t *pixels) noexcept
{
    const auto &w = *static_cast<const std::shared_ptr<Waiting> *>(waiting);
    // (A copy: `pixels` is gone after the call.)
    QImage image = QImage(pixels, width, height, static_cast<qsizetype>(width) * 4, QImage::Format_ARGB32_Premultiplied)
                           .copy();
    const QMutexLocker held(&w->lock);
    w->image = std::move(image);
}

extern "C" void ost_pdf_finish(void *waiting) noexcept
{
    const std::unique_ptr<std::shared_ptr<Waiting>> w(static_cast<std::shared_ptr<Waiting> *>(waiting));
    const QMutexLocker held(&(*w)->lock);
    // On the response's own thread, which may delete it first.
    if (PdfPageResponse *r = (*w)->response)
        QMetaObject::invokeMethod(r, &QQuickImageResponse::finished, Qt::QueuedConnection);
}

extern "C" void ost_pdf_request(uint64_t document, uint32_t page, int width, void *waiting) noexcept;

namespace {
// "image://pdfpage/<document>/<page>", `sourceSize.width` pixels wide.
class PdfPageProvider : public QQuickAsyncImageProvider
{
public:
    QQuickImageResponse *requestImageResponse(const QString &id, const QSize &requestedSize) override
    {
        auto *response = new PdfPageResponse;
        const qsizetype slash = id.indexOf(QLatin1Char('/'));
        bool page = false;
        const uint32_t index = QStringView(id).mid(slash + 1).toUInt(&page);
        // Document 0 is none.
        const uint64_t document = page ? QStringView(id).left(slash).toULongLong() : 0;
        ost_pdf_request(document, index, requestedSize.width(), new std::shared_ptr<Waiting>(response->waiting()));
        return response;
    }
};
} // namespace

extern "C" void ost_add_pdf_provider(void *engine) noexcept
{
    if (engine)
        static_cast<QQmlEngine *>(engine)->addImageProvider(QStringLiteral("pdfpage"), new PdfPageProvider);
}
