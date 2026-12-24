#!/usr/bin/env python3
"""Speak each script line with Piper, join the lines with silence, and write the timeline.
usage: narrate.py PART_DIR WORK_DIR [gap=0.45]
  PART_DIR/script.txt: one "label | text" per line. [[name]] marks a moment inside a line (timed by its position in
  the line); {written=spoken} gives a spelling for the voice only.
  env: PIPER_MODEL, PIPER_SILENCE (pause between sentences inside a line, default 0.35), PIPER_LENGTH (default 1.0)
Writes WORK_DIR/narration.wav (48 kHz, -16 LUFS), timeline.json (sentences, moments, total) and captions.srt."""
import json, os, re, subprocess, sys, tempfile
import numpy as np, soundfile as sf

part, D = sys.argv[1], sys.argv[2]; gap = float(sys.argv[3]) if len(sys.argv) > 3 else 0.45
model = os.environ['PIPER_MODEL']; lead, tail = 0.6, 5.6
rows = [[x.strip() for x in l.split('|', 1)] for l in open(f'{part}/script.txt') if '|' in l and not l.startswith('#')]
spoken = lambda s: re.sub(r'\{[^=}]*=([^}]*)\}', r'\1', s)
written = lambda s: re.sub(r'\s+', ' ', re.sub(r'\[\[\w+\]\]', '', re.sub(r'\{([^=}]*)=[^}]*\}', r'\1', s))).strip()

def trim(x, sr, floor=0.004, keep=0.04):
    w = int(0.01 * sr); n = len(x) // w; r = np.sqrt((x[:n * w].reshape(n, w) ** 2).mean(1)); on = np.where(r > floor)[0]
    a = max(0, on[0] * w - int(keep * sr)); b = min(len(x), (on[-1] + 1) * w + int(keep * sr))
    y = x[a:b].copy(); f = int(0.01 * sr); y[:f] *= np.linspace(0, 1, f); y[-f:] *= np.linspace(1, 0, f)
    return y

out, sent, mom, t = [], [], {}, lead
with tempfile.TemporaryDirectory() as tmp:
    for label, raw in rows:
        s = spoken(raw); text = re.sub(r'\s+', ' ', re.sub(r'\[\[\w+\]\]', '', s)).strip(); f = f'{tmp}/{label}.wav'
        subprocess.run([sys.executable, '-m', 'piper', '-m', model, '--sentence-silence', os.environ.get('PIPER_SILENCE', '0.35'),
                        '--length-scale', os.environ.get('PIPER_LENGTH', '1.0'), '-f', f], input=text.encode(), check=True, stderr=subprocess.DEVNULL)
        x, sr = sf.read(f); x = trim(x if x.ndim == 1 else x[:, 0], sr); d = len(x) / sr
        # letters are a fair stand-in for time inside one line; a full stop costs about as much as six letters
        weight = lambda z: sum(6 if c in '.:?!' else 3 if c == ',' else 1 for c in re.sub(r'\[\[\w+\]\]', '', z) if c.isalnum() or c in '.,:?!')
        for m in re.finditer(r'\[\[(\w+)\]\]', s): mom[m[1]] = {'start': round(t + d * weight(s[:m.start()]) / weight(s), 3)}
        sent.append({'label': label, 'text': written(raw), 'start': round(t, 3), 'end': round(t + d, 3)})
        out += [x, np.zeros(int(gap * sr))]; t += d + gap; print(f'{label:10} {d:5.1f}s')
total = np.ceil((t - gap + tail) * 30) / 30
x = np.concatenate([np.zeros(int(lead * sr))] + out); n = int(total * sr); x = np.pad(x, (0, max(0, n - len(x))))[:n]
sf.write(f'{D}/narration_raw.wav', x, sr)
probe = subprocess.run(['ffmpeg', '-hide_banner', '-i', f'{D}/narration_raw.wav', '-af', 'loudnorm=I=-16:TP=-2:LRA=11:print_format=json', '-f', 'null', '-'],
                       capture_output=True, text=True, check=True).stderr
j = json.loads(probe[probe.rindex('{'):probe.rindex('}') + 1])
subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', f'{D}/narration_raw.wav', '-af', 'loudnorm=I=-16:TP=-2:LRA=11:linear=true:measured_I={input_i}:measured_TP={input_tp}:'
                'measured_LRA={input_lra}:measured_thresh={input_thresh}:offset={target_offset}'.format(**j), '-ar', '48000', f'{D}/narration.wav'], check=True)
json.dump({'total': round(float(total), 3), 'sentences': sent, 'moments': mom}, open(f'{D}/timeline.json', 'w'), indent=1)
ts = lambda s: f'{int(s // 3600):02d}:{int(s // 60) % 60:02d}:{int(s) % 60:02d},{int(s * 1000) % 1000:03d}'
open(f'{D}/captions.srt', 'w').write('\n'.join(f'{i}\n{ts(s["start"])} --> {ts(s["end"])}\n{s["text"]}\n' for i, s in enumerate(sent, 1)))
print(f'total {total:.1f}s')
