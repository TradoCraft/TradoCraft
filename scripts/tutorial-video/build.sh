#!/usr/bin/env bash
# build.sh PART_DIR OUT.mp4: narration, captions and the last take (record.sh) into the finished video.
set -euo pipefail
. "$(dirname "$0")/env.sh"
PART="$(cd "$1" && pwd)"; OUT="$2"; W="$VIDEO_WORK"
[ -n "${KEEP_VOICE:-}" ] || "$VIDEO_PY" "$HERE/narrate.py" "$PART" "$W"
"$VIDEO_PY" "$HERE/make_scene.py" "$PART/scene.py" "$W"
"$VIDEO_PY" "$HERE/compose_beats.py" "$W" "$W/marks.json" "$W/take.mkv" "$(cat "$PART/beats")" & A=$!
node "$HERE/render_overlay.cjs" "$W/scene.html" "$W/timeline.json" "$W/overlay" & B=$!
wait $A || { kill $B; exit 1; }; wait $B
N=$("$VIDEO_PY" -c "import json;print(round(json.load(open('$W/timeline.json'))['total']*30))")
ffmpeg -v error -y -i "$W/base.mp4" -f concat -safe 0 -i "$W/overlay/list.txt" -i "$W/narration.wav" \
  -filter_complex "[0:v]tpad=stop=3:stop_mode=clone[b];[1:v]fps=30[o];[b][o]overlay=format=auto,format=yuv420p[v]" -map "[v]" -map 2:a \
  -frames:v "$N" -c:v libx264 -preset slow -crf 18 -r 30 -c:a aac -b:a 160k -metadata title="$(cat "$PART/title")" -movflags +faststart "$OUT"
"$VIDEO_PY" "$HERE/lumastat.py" "$OUT"
ffprobe -v error -show_entries format=duration,size -of default=nw=1 "$OUT"
