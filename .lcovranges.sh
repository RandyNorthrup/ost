#!/bin/sh
# Prints the uncovered line ranges of fork D's files from an lcov file (temporary, not committed).
awk '
/^SF:/ { f=$0; sub(/^SF:.*\/src\//,"src/",f); keep=(f ~ /src\/calling\/(webrtc_audio|webrtc_video|turn|media|ice|codec|sdp|send_bwe|apm|audio_codec|datachannel|rtcp|rtp|pixfmt|frames|twcc|srtp|video|task_guard)\.rs/); prev=-5; start=-1; miss=0; tot=0; out="" }
keep && /^DA:/ { split(substr($0,4),a,","); l=a[1]+0; tot++; if (a[2]==0) { miss++; if (l!=prev+1) { if (start>=0) out=out sprintf("%d-%d ", start, prev); start=l } prev=l } }
keep && /^end_of_record/ { if (start>=0) out=out sprintf("%d-%d", start, prev); print "== " f " missed " miss "/" tot; print out; keep=0 }
' "$1"
