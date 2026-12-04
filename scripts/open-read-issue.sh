#!/usr/bin/env bash
set -euo pipefail

title="Daily ESPN read check failed"
body_file="${1:-}"
if [[ -z "$body_file" || ! -f "$body_file" ]]; then
  echo "usage: open-read-issue.sh <failure-log>" >&2
  exit 2
fi

if [[ "${LIVE_CHECK_DRY_RUN:-}" == "1" ]]; then
  echo "dry-run issue: $title"
  exit 0
fi

existing="$(gh issue list --state open --search "$title in:title" --json number --jq '.[0].number // empty')"
if [[ -n "$existing" ]]; then
  gh issue comment "$existing" --body-file "$body_file"
else
  gh issue create --title "$title" --body-file "$body_file"
fi
