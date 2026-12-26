#!/usr/bin/env bash
set -euo pipefail

: "${GH_TOKEN:?GH_TOKEN is required}"
: "${GH_REPO:?GH_REPO is required}"
: "${RELEASE_TAG:?RELEASE_TAG is required}"

if [[ ! "$RELEASE_TAG" =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]]; then
  echo "::error::Invalid release tag: $RELEASE_TAG"
  exit 1
fi

release_id="$(gh api "repos/$GH_REPO/releases/tags/$RELEASE_TAG" --jq '.id')"
assets_endpoint="repos/$GH_REPO/releases/$release_id/assets"

label_asset() {
  local filename="$1"
  local label="$2"
  local asset_id

  asset_id="$(gh api "$assets_endpoint" --jq ".[] | select(.name == \"$filename\") | .id" | head -n 1)"

  if [[ -z "$asset_id" ]]; then
    echo "::warning::Release asset not found; skipping label: $filename"
    return 0
  fi

  gh api --method PATCH "repos/$GH_REPO/releases/assets/$asset_id" -f "label=$label" >/dev/null
  echo "Applied label: $label"
}

label_asset "Pomo-Setup.exe" "Windows — Installer (64-bit) — Pomo-Setup.exe"
label_asset "pomo.exe" "Windows — Portable (64-bit) — pomo.exe"
label_asset "pomo.apk" "Android — APK — pomo.apk"
label_asset "pomo-unsigned.ipa" "iOS — Unsigned IPA (requires signing) — pomo-unsigned.ipa"
