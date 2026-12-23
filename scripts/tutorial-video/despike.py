"""Find 1-3 frame brightness spikes (blank/white flashes from the app redrawing) in a recording range and
write a copy with those frames replaced by the last good frame.  usage: despike.py IN.webm START DURATION OUT.mp4"""
import subprocess, sys, os, numpy as np
src, start, dur, out = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), sys.argv[4]
W, H = 96, 54
raw = subprocess.run(['ffmpeg', '-v', 'error', '-ss', str(start), '-t', str(dur), '-i', src, '-vf', f'scale={W}:{H},format=gray', '-f', 'rawvideo', '-'],
                     capture_output=True, check=True).stdout
f = np.frombuffer(raw, np.uint8).reshape(-1, H, W).astype(float)
m = f.mean(axis=(1, 2)); n = len(m); bad = np.zeros(n, bool)
# 1) whole-screen brightness spikes of 1-3 frames; 2) any 1-3 frame change that is undone afterwards (partial white bands, blank redraws)
for L in (1, 2, 3):
    for i in range(1, n - L):
        a, b = m[i - 1], m[i + L]
        ref = (a + b) / 2
        if abs(a - b) < 3 and all(abs(m[i + k] - ref) > 5 for k in range(L)): bad[i:i + L] = True
        d_in = np.abs(f[i] - f[i - 1]).mean(); d_skip = np.abs(f[i + L] - f[i - 1]).mean()
        if d_in > 2.5 and d_skip < 0.25 * d_in and all(np.abs(f[i + k] - f[i - 1]).mean() > 2.5 for k in range(L)): bad[i:i + L] = True
runs, i = [], 0
while i < n:
    if bad[i]:
        j = i
        while j + 1 < n and bad[j + 1]: j += 1
        runs.append((i, j)); i = j + 1
    else: i += 1
print(f'despike: {n} frames, {len(runs)} flash run(s): {[(a, b, round(start + a / int(os.environ.get('FPS','25')), 2)) for a, b in runs]}')
if os.environ.get('DRY'): sys.exit(0)
drop = '+'.join(f'between(n,{a},{b})' for a, b in runs)
# dropped frames leave a timestamp gap; fps=25 fills it by repeating the previous good frame
vf = ','.join(([f"select='not({drop})'"] if runs else []) + [f"fps={os.environ.get('FPS','25')}", 'fps=30', 'scale=1920:1080', 'format=yuv420p'])
subprocess.run(['nice', 'ffmpeg', '-v', 'error', '-y', '-ss', str(start), '-t', str(dur), '-i', src, '-an', '-vf', vf, '-c:v', 'libx264', '-crf', '15', out], check=True)
