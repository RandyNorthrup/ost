// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// One of OST's own sounds (assets/sounds, MP3s) as samples: Qt decodes it,
// and OST plays it itself (src/calling/sounds.rs in the engine), on the
// speaker chosen by its name (TASK-1332). Qt's own players aim at the
// number a speaker had when Qt listed it, and Qt never lists them again
// once the sound server was started again. No speaker is asked for here.
#include <QtCore/QCoreApplication>
#include <QtCore/QDebug>
#include <QtCore/QFile>
#include <QtCore/QString>
#include <QtCore/QThread>
#include <QtCore/QTimer>
#include <QtCore/QUrl>
#include <QtMultimedia/QAudioBuffer>
#include <QtMultimedia/QAudioDecoder>
#include <QtMultimedia/QAudioFormat>
#include <QtQml/QQmlFile>
#include <utility>
#include <vector>

// The samples, left and right in turn; none when the file couldn't be read.
// Called once per ost_sound_decode, always, on the decoding's own thread.
extern "C" void ost_sound_decoded(void *asked, const qint16 *samples, size_t count) noexcept;

namespace {
// Longer than any of the sounds takes (the longest, 8 s, in well under one).
constexpr int kDecodeLimitMs = 10000;

// One file, on a thread of its own: decoded on the GUI thread, a ring held
// the window for up to 30 ms (TASK-1332).
class Decoding : public QThread
{
public:
    // (OST quitting ends one still at work, before the application goes.)
    Decoding(QString path, int rate, void *asked)
        : QThread(QCoreApplication::instance())
        , m_path(std::move(path))
        , m_rate(rate)
        , m_asked(asked)
    {
        connect(this, &QThread::finished, this, &QObject::deleteLater);
        connect(QCoreApplication::instance(), &QCoreApplication::aboutToQuit, this, [this] { end(); });
    }
    ~Decoding() override { end(); }
    Q_DISABLE_COPY_MOVE(Decoding)

protected:
    void run() override
    {
        QAudioFormat format;
        format.setSampleRate(m_rate);
        format.setChannelCount(2);
        format.setSampleFormat(QAudioFormat::Int16);
        QFile file(m_path);
        std::vector<qint16> samples;
        // The format of samples that came in another than asked for.
        QAudioFormat other;
        QString why;
        if (file.open(QIODevice::ReadOnly)) {
            QAudioDecoder decoder;
            decoder.setAudioFormat(format);
            connect(&decoder, &QAudioDecoder::bufferReady, &decoder, [&] {
                const QAudioBuffer buffer = decoder.read();
                if (!buffer.isValid())
                    return;
                if (buffer.format() != format) {
                    other = buffer.format();
                    return;
                }
                const qint16 *data = buffer.constData<qint16>();
                samples.insert(samples.end(), data, data + buffer.sampleCount());
            });
            connect(&decoder, &QAudioDecoder::finished, &decoder, [this] { exit(kDone); });
            connect(&decoder, qOverload<QAudioDecoder::Error>(&QAudioDecoder::error), &decoder,
                    [this](QAudioDecoder::Error) { exit(kFailed); });
            QTimer::singleShot(kDecodeLimitMs, &decoder, [this] { exit(kLate); });
            decoder.setSourceDevice(&file);
            decoder.start();
            const int end = exec();
            if (end == kFailed)
                why = QStringLiteral("the decoder failed: ") + decoder.errorString();
            else if (end == kLate)
                why = QStringLiteral("not done in time");
            else if (samples.empty())
                // (A decoder that answers in a format of its own, not the one asked for.)
                why = other.isValid() ? QStringLiteral("the samples came as ") + QDebug::toString(other)
                                      : QStringLiteral("no samples came");
        } else {
            why = QStringLiteral("not opened: ") + file.errorString();
        }
        if (isInterruptionRequested())
            samples.clear();
        else if (!why.isEmpty()) {
            qWarning("SOUND not decoded: %s (%s)", qPrintable(m_path), qPrintable(why));
            samples.clear();
        }
        ost_sound_decoded(m_asked, samples.data(), samples.size());
    }

private:
    enum End { kDone, kFailed, kLate };
    void end()
    {
        requestInterruption();
        quit();
        wait();
    }

    const QString m_path;
    const int m_rate;
    void *const m_asked;
};
} // namespace

// Decode the file at `url` (a compiled-in one too) to 16-bit stereo at
// `rate` Hz, on a thread of its own; ost_sound_decoded gets `asked` back
// there. On the GUI thread, which waits for nothing.
extern "C" void ost_sound_decode(const QString *url, int rate, void *asked) noexcept
{
    try {
        (new Decoding(QQmlFile::urlToLocalFileOrQrc(QUrl(*url)), rate, asked))->start();
    } catch (...) {
        ost_sound_decoded(asked, nullptr, 0);
    }
}
