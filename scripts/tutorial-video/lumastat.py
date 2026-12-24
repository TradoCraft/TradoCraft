"""Report brightness swings of a video: largest frame-to-frame change of the mean luma (0-255) and how many frames exceed a step.
usage: lumastat.py VIDEO [step=8]"""
import subprocess, sys, numpy as np
v = sys.argv[1]; step = float(sys.argv[2]) if len(sys.argv) > 2 else 8
raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', v, '-vf', 'fps=30,scale=96:54,format=gray', '-f', 'rawvideo', '-'], capture_output=True, check=True).stdout
m = np.frombuffer(raw, np.uint8).reshape(-1, 54, 96).astype(float).mean(axis=(1, 2)); d = np.abs(np.diff(m))
if not len(m): sys.exit(f'{v}: no frames')
# opposing swings of >=10% of full range (25 levels) inside any 1 s window: the general-flash pattern
swing = max(np.ptp(m[i:i + 31]) for i in range(max(1, len(m) - 30)))
worst = f'max step {d.max():.1f} at {d.argmax()/30:.2f}s' if len(d) else 'no steps'
print(f'{v}: {len(m)} frames | {worst} | steps > {step}: {int((d>step).sum())} | worst 1-s swing {swing:.0f}')


def reversals(m, size=25):
    """Frames at which the brightness has moved `size` levels against the previous large move, slow changes included."""
    ev = []; lo = hi = m[0]; dirn = 0
    for i, x in enumerate(m):
        lo = min(lo, x); hi = max(hi, x)
        if dirn <= 0 and x - lo >= size: ev.append(i); dirn = 1; hi = lo = x
        elif dirn >= 0 and hi - x >= size: ev.append(i); dirn = -1; hi = lo = x
    return ev


def most_per_second(ev, fps=30):
    """The most events in any one second: the fullest window starts at an event."""
    return max((sum(1 for e in ev if s <= e < s + fps) for s in ev), default=0)


ev = reversals(m)
print(f'large opposing changes: {len(ev)} total, at most {most_per_second(ev)} within any 1 s')
