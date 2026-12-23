"""Report brightness swings of a video: largest frame-to-frame change of the mean luma (0-255) and how many frames exceed a step.
usage: lumastat.py VIDEO [step=8]"""
import subprocess, sys, numpy as np
v = sys.argv[1]; step = float(sys.argv[2]) if len(sys.argv) > 2 else 8
raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', v, '-vf', 'fps=30,scale=96:54,format=gray', '-f', 'rawvideo', '-'], capture_output=True, check=True).stdout
m = np.frombuffer(raw, np.uint8).reshape(-1, 54, 96).astype(float).mean(axis=(1, 2)); d = np.abs(np.diff(m))
# opposing swings of >=10% of full range (25 levels) inside any 1 s window: the general-flash pattern
sw = []
for i in range(len(m) - 30):
    w = m[i:i + 31]; sw.append(w.max() - w.min())
print(f'{v}: {len(m)} frames | max step {d.max():.1f} at {d.argmax()/30:.2f}s | steps > {step}: {int((d>step).sum())} | worst 1-s swing {max(sw):.0f}')
# count direction reversals of >=25 levels within a sliding second
ev = []; last = m[0]; dirn = 0
for i, x in enumerate(m):
    if abs(x - last) >= 25:
        nd = 1 if x > last else -1
        if nd != dirn: ev.append(i / 30); dirn = nd
        last = x
    elif (x - last) * dirn < 0 and abs(x - last) < 25: pass
    else: last = x if dirn == 0 else last
per_sec = max((sum(1 for e in ev if t <= e < t + 1) for t in np.arange(0, len(m) / 30, 0.25)), default=0)
print(f'large opposing changes: {len(ev)} total, at most {per_sec} within any 1 s')
