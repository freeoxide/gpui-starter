#!/usr/bin/env bash
set -euo pipefail

: "${GH_TOKEN:?GH_TOKEN must be set}"

export GH_REPO="${GITHUB_REPOSITORY:-$(gh repo view --json nameWithOwner --jq .nameWithOwner)}"

PR_TTL_DAYS="${PR_TTL_DAYS:-3}"
# why: GitHub deletes a cache that has not been read for 7 days.
BRANCH_TTL_DAYS="${BRANCH_TTL_DAYS:-7}"
KEEP_PER_FAMILY="${KEEP_PER_FAMILY:-1}"

for value in "$PR_TTL_DAYS" "$BRANCH_TTL_DAYS" "$KEEP_PER_FAMILY"; do
  if [[ ! "$value" =~ ^[0-9]+$ ]]; then
    echo "invalid number: $value" >&2
    exit 1
  fi
done

echo "Cache cleanup for ${GH_REPO}: newest ${KEEP_PER_FAMILY} per family, pr=${PR_TTL_DAYS}d branch=${BRANCH_TTL_DAYS}d${DRY_RUN:+ (dry run)}"

selected="$(gh cache list --limit 1000 --json id,ref,key,createdAt,lastAccessedAt,sizeInBytes |
  jq -r \
    --argjson pr_ttl "$PR_TTL_DAYS" \
    --argjson branch_ttl "$BRANCH_TTL_DAYS" \
    --argjson keep "$KEEP_PER_FAMILY" '
    def family: .key | sub("(-[0-9a-f]{8,})+$"; "");
    def idle_days: (now - (.lastAccessedAt | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601)) / 86400;
    def ttl: if .ref | startswith("refs/pull/") then $pr_ttl else $branch_ttl end;
    group_by([.ref, family])[]
    | sort_by(.createdAt) | reverse | to_entries[]
    | (if .key >= $keep then "superseded" elif (.value | idle_days >= ttl) then "stale" else "keep" end) as $verdict
    | [$verdict, .value.id, .value.sizeInBytes, .value.ref, .value.key]
    | @tsv')"

failed=0
deleted=0
while IFS=$'\t' read -r verdict id size ref key; do
  [ -n "$id" ] || continue
  printf '%-10s %6d MiB  %s  %s\n' "$verdict" "$((size / 1048576))" "$ref" "$key"
  if [ "$verdict" = keep ]; then
    continue
  fi
  deleted=$((deleted + 1))
  if [ -n "${DRY_RUN:-}" ]; then
    continue
  fi
  if error="$(gh cache delete "$id" 2>&1)"; then
    continue
  fi
  case "$error" in
    *"HTTP 404"* | *"Could not find a cache"*) echo "already gone: $key" ;;
    *)
      echo "could not delete $key: $error" >&2
      failed=1
      ;;
  esac
done <<<"$selected"

echo "Selected ${deleted} cache(s) for deletion"
exit "$failed"
