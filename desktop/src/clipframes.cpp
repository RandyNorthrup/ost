// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Recording a video clip as Teams' recorder does: what the recorder's
// picture shows (the camera, the screen, the microphone picture, and later
// backdrops, effects and drawings) is what gets recorded. The helper item
// (ClipFrames, src/clip_frames.rs) sits inside that picture; it grabs its
// parent 30 times a second at the clip's size and feeds the frames, with
// the microphone's sound, to a QMediaRecorder writing an H.264/AAC MP4.
// Grabbing is slower than 30 frames a second and Qt's encoder times frames
// by their count, so the newest picture is sent on every tick and the
// picture itself is refreshed as often as it can be grabbed.
//
// The sound goes in as buffers (a QAudioBufferInput), never through a Qt
// microphone: clip_frames.rs opens only the microphone chosen for the clip
// and hands its samples over (ost_clip_frames_take_audio); with the
// microphone off nothing is opened and the clip's sound is silence (the
// MP4 muxer waits for an audio track to interleave, and stalls without).
#include <QtCore/QByteArray>
#include <QtCore/QElapsedTimer>
#include <QtCore/QHash>
#include <QtCore/QList>
#include <QtCore/QPointer>
#include <QtCore/QTimer>
#include <QtCore/QUrl>
#include <QtGui/QImage>
#include <QtMultimedia/QAudioBuffer>
#include <QtMultimedia/QAudioBufferInput>
#include <QtMultimedia/QAudioFormat>
#include <QtMultimedia/QMediaCaptureSession>
#include <QtMultimedia/QMediaFormat>
#include <QtMultimedia/QMediaRecorder>
#include <QtMultimedia/QVideoFrame>
#include <QtMultimedia/QVideoFrameFormat>
#include <QtMultimedia/QVideoFrameInput>
#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickItemGrabResult>

extern "C" void ost_clip_frames_recorded(void *helper, long long ms) noexcept;
extern "C" void ost_clip_frames_stopped(void *helper, const char *path) noexcept;
extern "C" void ost_clip_frames_failed(void *helper, const char *message) noexcept;
// Up to `max` of the clip microphone's samples (mono 16-bit, at the rate
// given to prepare) copied to `out`, oldest first (with silence where some
// had to be let go); the count, or -1 when no microphone is open (the
// clip's sound is then silence).
extern "C" long long ost_clip_frames_take_audio(void *helper, qint16 *out, long long max) noexcept;

namespace {

// Sound is sent this far behind the recording's clock, so the microphone's
// blocks are in by the time their stretch is due (any shortfall is filled
// with silence; the rest is sent when the recording stops).
constexpr qint64 kAudioLagUs = 100000;
// Buffers the encoder hasn't taken yet, kept at most (about 2 s at a tick
// each); older ones go.
constexpr int kAudioQueueMax = 60;
// How long Stop waits for the encoder to take the last of the sound.
constexpr int kStopDrainMs = 2000;

struct ClipRecording
{
    QMediaCaptureSession session;
    QMediaRecorder recorder;
    QAudioBufferInput *audio = nullptr;
    QAudioFormat audioFormat;
    qint64 audioSent = 0;
    QList<QAudioBuffer> audioQueue;
    void *helper = nullptr;
    QVideoFrameInput *frames = nullptr;
    QTimer ticker;
    QPointer<QQuickItem> source;
    QSharedPointer<QQuickItemGrabResult> pending;
    QSize size;
    bool paused = false;
    // Stop was asked for: the recorder stops once the sound is all in.
    bool stopping = false;
    // The encoder took the last frame (or asked for more since): a frame
    // is made only when it has room.
    bool ready = true;
    // The recording's own clock (paused time left out), which stamps each
    // frame: frames come as fast as the picture can be grabbed, so their
    // times can't be counted from a frame rate.
    QElapsedTimer clock;
    qint64 before = 0;
    qint64 last = -1;
    qint64 now() const { return before + (clock.isValid() ? clock.nsecsElapsed() / 1000 : 0); }
    QImage latest;

    ~ClipRecording()
    {
        // Nothing reaches the item (or this) once it's going: tearing the
        // session down can make the recorder say it stopped or failed.
        QObject::disconnect(&recorder, nullptr, nullptr, nullptr);
        if (audio)
            QObject::disconnect(audio, nullptr, nullptr, nullptr);
        if (frames)
            QObject::disconnect(frames, nullptr, nullptr, nullptr);
        QObject::disconnect(&ticker, nullptr, nullptr, nullptr);
        ticker.stop();
        session.setRecorder(nullptr);
        session.setVideoFrameInput(nullptr);
        session.setAudioBufferInput(nullptr);
        delete frames;
        delete audio;
    }
};

QHash<void *, ClipRecording *> &recordings()
{
    static QHash<void *, ClipRecording *> map;
    return map;
}

void grab(ClipRecording *r)
{
    if (r->paused || r->pending || !r->source || !r->source->window())
        return;
    QSharedPointer<QQuickItemGrabResult> res = r->source->grabToImage(r->size);
    if (!res)
        return;
    r->pending = res;
    QObject::connect(res.data(), &QQuickItemGrabResult::ready, &r->ticker, [r]() {
        if (!r->pending)
            return;
        QImage img = r->pending->image();
        r->pending.reset();
        if (img.isNull() || r->paused)
            return;
        if (img.size() != r->size)
            img = img.scaled(r->size, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
        r->latest = img.convertToFormat(QImage::Format_RGBA8888);
    });
}

// The sound due by now (`lagUs` behind the clock): the microphone's
// samples, silence where it has none (or no microphone is open). It is
// always taken (so the clock's position and the microphone's samples stay
// matched, also across a pause), then queued; buffers the encoder has no
// room for wait for its next readyToSendAudioBuffer. Each carries its own
// start time, so one dropped from a full queue leaves a gap, not a shift.
void pumpAudio(ClipRecording *r, qint64 lagUs)
{
    const qint64 rate = r->audioFormat.sampleRate();
    const qint64 at = r->now() - lagUs;
    const qint64 due = r->paused || at <= 0 ? 0 : at * rate / 1000000 - r->audioSent;
    if (due > 0) {
        QByteArray pcm(due * qint64(sizeof(qint16)), '\0');
        ost_clip_frames_take_audio(r->helper, reinterpret_cast<qint16 *>(pcm.data()), due);
        r->audioQueue.append(QAudioBuffer(pcm, r->audioFormat, r->audioSent * 1000000 / rate));
        r->audioSent += due;
        while (r->audioQueue.size() > kAudioQueueMax)
            r->audioQueue.removeFirst();
    }
    while (!r->audioQueue.isEmpty()) {
        if (!r->audio->sendAudioBuffer(r->audioQueue.first()))
            return;
        r->audioQueue.removeFirst();
    }
}

// After Stop: stop the recorder once the encoder has taken every buffer
// (sendAudioBuffer refuses them after it stops), or when `force`d.
void finishStop(ClipRecording *r, bool force = false)
{
    if (!r->stopping || (!force && !r->audioQueue.isEmpty()))
        return;
    r->stopping = false;
    r->audioQueue.clear();
    r->recorder.stop();
}

// One tick: the newest picture goes to the encoder (when it has room), and
// a fresh grab starts if none is under way.
void tick(ClipRecording *r)
{
    pumpAudio(r, kAudioLagUs);
    grab(r);
    // No room in the encoder's queue: this tick's frame would be dropped,
    // so it isn't made.
    if (r->paused || r->latest.isNull() || !r->ready)
        return;
    // A frame of its own each time (the encoder keeps frames it is given).
    QVideoFrame frame(r->latest.copy());
    qint64 t = r->now();
    if (t <= r->last)
        t = r->last + 1;
    frame.setStartTime(t);
    frame.setEndTime(t + 33333);
    r->last = t;
    // Without room in the encoder's queue this tick's frame is dropped.
    r->ready = r->frames->sendVideoFrame(frame);
}

} // namespace

// Get ready to record `helper`'s parent item at `width` x `height`, with
// sound at `audio_rate` Hz mono (from ost_clip_frames_take_audio). The
// session and recorder are set up ahead of recording, so it starts at once.
extern "C" bool ost_clip_frames_prepare(void *helper, int audio_rate, int width, int height) noexcept
{
    auto *item = static_cast<QQuickItem *>(helper);
    if (!item || !item->parentItem() || audio_rate <= 0)
        return false;
    if (auto *old = recordings().take(helper))
        delete old;
    auto *r = new ClipRecording;
    r->helper = helper;
    r->source = item->parentItem();
    r->size = QSize(width > 0 ? width : 1280, height > 0 ? height : 720);
    QVideoFrameFormat format(r->size, QVideoFrameFormat::Format_RGBA8888);
    r->frames = new QVideoFrameInput(format);
    r->session.setVideoFrameInput(r->frames);
    QObject::connect(r->frames, &QVideoFrameInput::readyToSendVideoFrame, &r->ticker, [r]() { r->ready = true; });
    // Sound always goes in (silence with the microphone off): the MP4
    // muxer waits for an audio track to interleave, and stalls without one.
    r->audioFormat.setSampleRate(audio_rate);
    r->audioFormat.setChannelCount(1);
    r->audioFormat.setSampleFormat(QAudioFormat::Int16);
    r->audio = new QAudioBufferInput(r->audioFormat);
    r->session.setAudioBufferInput(r->audio);
    QObject::connect(r->audio, &QAudioBufferInput::readyToSendAudioBuffer, &r->ticker, [r]() {
        pumpAudio(r, kAudioLagUs);
        finishStop(r);
    });
    QMediaFormat mf(QMediaFormat::MPEG4);
    mf.setVideoCodec(QMediaFormat::VideoCodec::H264);
    mf.setAudioCodec(QMediaFormat::AudioCodec::AAC);
    r->recorder.setMediaFormat(mf);
    r->recorder.setVideoResolution(r->size);
    r->recorder.setQuality(QMediaRecorder::HighQuality);
    r->session.setRecorder(&r->recorder);
    // The recorder's news reaches the item from the event loop, never from
    // inside a call the item made (Stop can stop the recorder at once):
    // the item is never entered twice, and news for a recording released
    // in the meantime goes with its ticker.
    QObject::connect(
            &r->recorder, &QMediaRecorder::durationChanged, &r->ticker,
            [helper](qint64 ms) { ost_clip_frames_recorded(helper, ms); }, Qt::QueuedConnection);
    QObject::connect(
            &r->recorder, &QMediaRecorder::recorderStateChanged, &r->ticker,
            [helper, r](QMediaRecorder::RecorderState s) {
                if (s != QMediaRecorder::StoppedState)
                    return;
                const QByteArray file = r->recorder.actualLocation().toLocalFile().toUtf8();
                ost_clip_frames_stopped(helper, file.constData());
            },
            Qt::QueuedConnection);
    QObject::connect(
            &r->recorder, &QMediaRecorder::errorOccurred, &r->ticker,
            [helper](QMediaRecorder::Error, const QString &text) {
                const QByteArray msg = text.toUtf8();
                ost_clip_frames_failed(helper, msg.constData());
            },
            Qt::QueuedConnection);
    QObject::connect(&r->ticker, &QTimer::timeout, &r->ticker, [r]() { tick(r); });
    r->ticker.setTimerType(Qt::PreciseTimer);
    r->ticker.setInterval(33);
    r->paused = true;
    recordings().insert(helper, r);
    return true;
}

// Start recording to `path` (after prepare).
extern "C" bool ost_clip_frames_start(void *helper, const char *path) noexcept
{
    auto *r = recordings().value(helper);
    if (!r)
        return false;
    r->recorder.setOutputLocation(QUrl::fromLocalFile(QString::fromUtf8(path)));
    r->paused = false;
    r->before = 0;
    r->last = -1;
    r->audioSent = 0;
    r->audioQueue.clear();
    r->ready = true;
    r->clock.start();
    grab(r);
    r->recorder.record();
    r->ticker.start();
    // Qt 6.10's video encoder for frame inputs stays paused after record()
    // until the recording is paused and resumed once (seen on linuxlt:
    // without this only frames after a resume were encoded).
    QTimer::singleShot(150, &r->ticker, [r]() {
        if (r->paused || r->recorder.recorderState() != QMediaRecorder::RecordingState)
            return;
        r->recorder.pause();
        r->recorder.record();
    });
    return true;
}

extern "C" void ost_clip_frames_pause(void *helper) noexcept
{
    if (auto *r = recordings().value(helper)) {
        // The sound up to the pause goes in whole.
        pumpAudio(r, 0);
        r->paused = true;
        r->before = r->now();
        r->clock.invalidate();
        r->recorder.pause();
    }
}

extern "C" void ost_clip_frames_resume(void *helper) noexcept
{
    if (auto *r = recordings().value(helper)) {
        r->paused = false;
        r->clock.start();
        r->recorder.record();
    }
}

// Stop: the file is finished when ost_clip_frames_stopped is called.
extern "C" void ost_clip_frames_stop(void *helper) noexcept
{
    if (auto *r = recordings().value(helper)) {
        r->ticker.stop();
        // The sound up to now goes in (none after: paused), and the
        // recorder stops once the encoder has taken it all.
        pumpAudio(r, 0);
        r->paused = true;
        r->stopping = true;
        finishStop(r);
        if (r->stopping)
            QTimer::singleShot(kStopDrainMs, &r->ticker, [r]() { finishStop(r, true); });
    }
}

// Forget the recording (after it stopped, or when the item goes).
extern "C" void ost_clip_frames_release(void *helper) noexcept
{
    if (auto *r = recordings().take(helper))
        delete r;
}
