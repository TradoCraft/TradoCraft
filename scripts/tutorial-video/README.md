# Tutorial videos

Scripts that record a part of the tutorial video series from the real app.

```bash
scripts/tutorial-video/prepare.sh scripts/tutorial-video/parts/09-prices   # about 10 min, once per part
scripts/tutorial-video/record.sh scripts/tutorial-video/parts/09-prices    # one take, about 1 min
scripts/tutorial-video/build.sh scripts/tutorial-video/parts/09-prices out.mp4
```

- `prepare.sh` plays the earlier chapters with the end-to-end test and keeps the database and browser state.
- `record.sh` films one chapter; each beat in `record.spec.ts` gets a start and end time.
- `advance.sh NAME` makes the end of a good take the start of the next part, so `prepare.sh` is not needed again. It
  keeps the old start under NAME; `restore.sh NAME` goes back to it for another take.
- `build.sh` speaks `script.txt`, draws the captions of `scene.py`, and fits the beats to the lines (`beats`).
  `KEEP_VOICE=1` reuses the last narration.
- `check.py` compares the videos in `docs/media` with the main README: the length it gives, and whether there is sound.
  Run it before a commit with a video.

Files go to `target/tutorial-video` (`VIDEO_WORK`). Needed: a release build of `tradocraft-api` (and of
`tradocraft-worker`, for a part with a file named `worker`: it sends the mail), the Flutter web build and `npm ci` in `e2e/` (see [e2e/README.md](../../e2e/README.md)), PostgreSQL, Typst, ffmpeg, Xvfb, the fonts Liberation
Sans and DejaVu Sans Mono, and Python with `piper-tts`, `numpy` and `soundfile` (`VIDEO_PY`). The voice is Piper's
`en_US-ryan-high` (`PIPER_MODEL`). `VIDEO_CHROMIUM` selects a Chromium other than Playwright's own.
