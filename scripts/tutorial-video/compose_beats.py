#!/usr/bin/env python3
"""Cut a screen capture into beats and fit each beat to its narration line.
usage: compose_beats.py VIDEO_DIR MARKS_JSON VIDEO_WEBM BEATS [SHIFTS] [MAXSPEED]
  BEATS:  comma list of mark=sentence (in order), e.g. p2_start=hook,p2_open=open,...
  SHIFTS: optional comma list of sentence=seconds to move a cut (positive = later)
  MAXSPEED: optional comma list of mark=speed allowed above 2.4 (only for beats without dialogs or page changes; check lumastat)
Each beat starts 0.15 s before its line; a beat longer than its slot is sped up (at most 2.4x), a shorter one holds its
last frame. Writes clean.mp4 (despiked capture) and base.mp4 (despiked again at 30 fps; DEFLICKER=1 also
smooths the brightness, which changes the colours for a second or so around each dimmed screen)."""
import json, os, subprocess, sys
D, marks, webm, beats = sys.argv[1:5]
shifts = dict((k, float(v)) for k, v in (x.split('=') for x in sys.argv[5].split(','))) if len(sys.argv) > 5 and sys.argv[5] else {}
PY, T = os.environ.get('VIDEO_PY', 'python3'), os.path.dirname(os.path.abspath(__file__))
tl = json.load(open(f'{D}/timeline.json')); S = {s['label']: s for s in tl['sentences']}; total = tl['total']
maxs = dict((k, float(v)) for k, v in (x.split('=') for x in sys.argv[6].split(','))) if len(sys.argv) > 6 and sys.argv[6] else {}
M = json.load(open(marks)); order = [tuple(x.split('=')) for x in beats.split(',')]
R0 = M[order[0][0]][0] - 0.5; END = M[order[-1][0]][1] + 0.3
subprocess.run([PY, f'{T}/despike.py', webm, f'{R0:.3f}', f'{END - R0:.3f}', f'{D}/clean.mp4'], check=True, stdout=subprocess.DEVNULL, env={**os.environ, 'FPS': '30'})
cut = {m: S[s]['start'] - 0.15 + shifts.get(s, 0) for m, s in order}
ends = {m: (cut[order[i + 1][0]] if i + 1 < len(order) else total) for i, (m, _) in enumerate(order)}
seg = f'{D}/seg'; os.makedirs(seg, exist_ok=True); lst = []
lead = cut[order[0][0]]
if lead > 0.02:
    a0 = M[order[0][0]][0] - R0
    subprocess.run(['nice', 'ffmpeg', '-v', 'error', '-y', '-ss', f'{a0:.3f}', '-i', f'{D}/clean.mp4', '-an', '-vf',
                    f'trim=end_frame=1,tpad=stop_mode=clone:stop_duration={lead:.3f},trim=duration={lead:.3f},setpts=PTS-STARTPTS,fps=30,format=yuv420p',
                    '-c:v', 'libx264', '-crf', '15', f'{seg}/00_lead.mp4'], check=True)
    lst.append('00_lead.mp4')
for n, (m, s) in enumerate(order, 1):
    a, b = M[m]; a -= R0; b -= R0; ds = b - a; dd = ends[m] - cut[m]; v = ds / dd if ds >= dd else 1.0
    print(f'{m:12s} {s:9s} dest {cut[m]:7.2f}-{ends[m]:7.2f} ({dd:5.2f}s) src {ds:5.2f}s speed {v:.2f}x')
    assert v <= maxs.get(m, 2.4), (m, v)
    filt = f'setpts=(PTS-STARTPTS)/{v:.5f},fps=30,tpad=stop_mode=clone:stop_duration={dd:.3f},trim=duration={dd:.3f},setpts=PTS-STARTPTS,format=yuv420p'
    out = f'{n:02d}_{m}.mp4'
    subprocess.run(['nice', 'ffmpeg', '-v', 'error', '-y', '-ss', f'{a:.3f}', '-t', f'{ds:.3f}', '-i', f'{D}/clean.mp4', '-an', '-vf', filt,
                    '-c:v', 'libx264', '-crf', '15', '-r', '30', f'{seg}/{out}'], check=True)
    lst.append(out)
open(f'{seg}/list.txt', 'w').write(''.join(f"file '{x}'\n" for x in lst))
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'concat', '-safe', '0', '-i', f'{seg}/list.txt', '-c', 'copy', f'{D}/base_raw.mp4'], check=True)
passes = [('base_raw', 'base1', 91), ('base1', 'base', 45)] if os.environ.get('DEFLICKER') else []
if not passes: os.replace(f'{D}/base_raw.mp4', f'{D}/base.mp4')
for a, b, size in passes:
    subprocess.run(['nice', 'ffmpeg', '-v', 'error', '-y', '-i', f'{D}/{a}.mp4', '-vf', f'deflicker=size={size}:mode=am,format=yuv420p',
                    '-c:v', 'libx264', '-crf', '15', f'{D}/{b}.mp4'], check=True)
dur = subprocess.check_output(['ffprobe', '-v', 'error', '-show_entries', 'format=duration', '-of', 'csv=p=0', f'{D}/base.mp4']).decode().strip()
subprocess.run([PY, f'{T}/despike.py', f'{D}/base.mp4', '0', dur, f'{D}/base_ds.mp4'], check=True, env={**os.environ, 'FPS': '30'},
               stdout=subprocess.DEVNULL)
os.replace(f'{D}/base_ds.mp4', f'{D}/base.mp4')
n = subprocess.check_output(['ffprobe', '-v', 'error', '-count_frames', '-select_streams', 'v:0', '-show_entries', 'stream=nb_read_frames',
                             '-of', 'csv=p=0', f'{D}/base.mp4']).decode().strip()
print(f'base.mp4: {n} frames, narration {total:.2f}s = {round(total * 30)} frames')
