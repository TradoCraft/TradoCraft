#!/usr/bin/env bash
# Checks the wiki pages in docs/wiki: every [[Page Name]] or [[text|Page Name]] link must point at an
# existing page (spaces become hyphens, .md is added), and every relative Markdown link must exist.
# Usage: scripts/check-wiki-links.sh
set -euo pipefail
cd "$(dirname "$0")/../docs/wiki"

bad=0
shopt -s nullglob
for f in *.md; do
  # [[...]] links
  while IFS= read -r link; do
    target="${link##*|}"
    target="${target%%#*}"
    [[ -z "$target" ]] && continue
    page="${target// /-}.md"
    [[ -f "$page" ]] || { echo "$f: [[${link}]] has no page ${page}"; bad=1; }
  done < <(grep -oE '\[\[[^]]+\]\]' "$f" | sed -E 's/^\[\[//; s/\]\]$//' || true)
  # relative [text](path) links, skipping URLs, anchors and mailto
  while IFS= read -r path; do
    path="${path%%#*}"
    [[ -z "$path" ]] && continue
    [[ -e "$path" || -e "${path}.md" ]] || { echo "$f: link to ${path} does not exist"; bad=1; }
  done < <(grep -oE '\]\([^)]+\)' "$f" | sed -E 's/^\]\(//; s/\)$//' | grep -vE '^(https?:|mailto:|#)' || true)
done

[[ -f Home.md ]] || { echo "docs/wiki/Home.md is missing"; bad=1; }
exit "$bad"
