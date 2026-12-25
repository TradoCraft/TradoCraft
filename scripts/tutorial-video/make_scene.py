#!/usr/bin/env python3
"""Write a tutorial-part overlay scene (scene.html) from a small Python config.
usage: make_scene.py CONFIG.py WORK_DIR   (common.py is loaded first)
The config defines: PART ('four'), TITLE, SUB, HAT (or ''), ENDLINE, NEXT, and ITEMS: a list of dicts
  {'id':..., 'html': '<div class="pill">..</div>' or card html, 'show': 'JS start expr', 'hide': 'JS end expr'}
and optional LIT: list of (element id, JS time expr) to light up, and EXTRA_CSS."""
import sys, os
cfg = {}; exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'common.py')).read(), cfg); exec(open(sys.argv[1]).read(), cfg); D = sys.argv[2]
items = '\n'.join(f'<div id="{i["id"]}">{i["html"]}</div>' if not i['html'].lstrip().startswith('<div class="card"') else
                  i['html'].replace('<div class="card"', f'<div id="{i["id"]}" class="card"', 1) for i in cfg['ITEMS'])
shows = '\n  '.join(f"vis($('{i['id']}'), t, {i['show']}, {i['hide']});" for i in cfg['ITEMS'])
lits = '\n  '.join(f"lit('{e}', t, {x});" for e, x in cfg.get('LIT', []))
hat = f'<div class="h" style="top:55vh;font-size:3.6vh;color:var(--amber);font-weight:400">{cfg["HAT"]}</div>' if cfg.get('HAT') else ''
html = f'''<!doctype html>
<html><head><meta charset="utf-8">
<style>
  :root {{ --ink:#f3f7f7; --mute:#a9bfc1; --bg:#0b1d22; --teal:#14a3a3; --amber:#f2b04c; }}
  html,body {{ margin:0; width:100%; height:100%; background:transparent; overflow:hidden; font-family:'Liberation Sans','DejaVu Sans',sans-serif; color:var(--ink); }}
  #bg {{ position:absolute; inset:0; background:radial-gradient(120% 90% at 30% 20%, #12323a 0%, var(--bg) 60%); }}
  .h {{ position:absolute; left:0; width:100%; text-align:center; font-weight:700; }}
  .pill {{ position:absolute; right:3vw; bottom:7.5vh; padding:1.7vh 2.6vw; border-radius:3vh; background:rgba(11,29,34,.93); border:.3vh solid var(--teal); font-size:3.2vh; font-weight:700; white-space:nowrap; }}
  .pill.l {{ left:3vw; right:auto; }}
  .pill.c {{ left:50%; right:auto; transform:translateX(-50%); }}
  .pill em {{ font-style:normal; color:var(--amber); font-weight:400; font-size:2.6vh; margin-left:1.4vw; }}
  .card {{ position:absolute; right:2vw; top:20vh; width:27vw; padding:2.2vh 1.8vw; border-radius:2vh; background:rgba(11,29,34,.95); border:.3vh solid var(--teal); }}
  .card h3 {{ margin:0 0 1.6vh; font-size:2.6vh; color:var(--mute); font-weight:400; }}
  .row {{ display:flex; flex-direction:column; gap:.3vh; padding:1.2vh 0; border-top:.2vh solid rgba(255,255,255,.12); font-size:2.8vh; font-weight:700; }}
  .row:first-of-type {{ border-top:none; }}
  .row code {{ font-family:'DejaVu Sans Mono',monospace; font-size:2.2vh; color:var(--amber); font-weight:400; }}
  .row span {{ font-weight:400; color:var(--mute); font-size:2.3vh; }}
  .tag {{ color:var(--amber); }}
  {cfg.get('EXTRA_CSS', '')}
</style></head>
<body>
<div id="bg"></div>
<div id="title">
  <div class="h" style="top:28vh;font-size:4vh;color:var(--mute);font-weight:400">TradoCraft tutorial · part {cfg['PART']}</div>
  <div class="h" style="top:36vh;font-size:11vh">{cfg['TITLE']}</div>
  <div class="h" style="top:{'50' if cfg.get('HAT') else '55'}vh;font-size:3.4vh;color:{'var(--mute)' if cfg.get('HAT') else 'var(--amber)'};font-weight:400">{cfg['SUB']}</div>
  {hat}
</div>
{items}
<div id="endcard">
  <div class="h" style="top:24vh;font-size:8vh">Trado<span style="color:var(--teal)">Craft</span></div>
  <div class="h" style="top:40vh;font-size:4.2vh;color:var(--mute);font-weight:400">{cfg['ENDLINE']}</div>
  <div class="h" style="top:53vh;font-size:5vh;color:var(--amber)">{cfg['NEXT']}</div>
  <div class="h" style="bottom:6vh;font-size:2.6vh;color:var(--mute);font-weight:400">Footage: the real app in a tutorial environment, sped up in places. AI-generated voiceover.</div>
</div>
<script>
const spec = window.__CV_SPEC, tl = spec.timeline, S = {{}}, M = tl.moments || {{}};
for (const s of tl.sentences) S[s.label] = s;
const L = tl.sentences.map(s => s.label);
const clamp=(x,a=0,b=1)=>Math.min(b,Math.max(a,x)), ramp=(t,a,b)=>clamp((t-a)/(b-a));
const $=id=>document.getElementById(id);
const vis=(el,t,a,b,f=0.4)=>{{ const o=Math.min(ramp(t,a,a+f),1-ramp(t,b-f,b)); el.style.opacity=o; el.style.display=o<=0.001?'none':'block'; }};
const lit=(id,t,at)=>{{ $(id).style.opacity = 0.18+0.82*ramp(t,at,at+0.4); }};
const total = spec.duration, endIn = S.close.end + 0.3;
function seek(t){{
  const X = S[L[1]].start - 0.2;
  // never fully opaque: such a picture is saved without alpha, and ffmpeg drops frames when the format changes
  $('bg').style.opacity = 0.996*Math.max(1-ramp(t,X-1.4,X+0.4), ramp(t,endIn,endIn+1.8));
  vis($('title'), t, -1, X+0.4, 1.6);
  {shows}
  {lits}
  vis($('endcard'), t, endIn+0.2, total+1, 1.8);
  return document.fonts.ready;
}}
window.craftvideo = {{ seek }};
</script>
</body></html>
'''
open(f'{D}/scene.html', 'w').write(html)
print('wrote', f'{D}/scene.html')
