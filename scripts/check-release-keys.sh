#!/usr/bin/env bash
set -euo pipefail

readonly SIGNING_SETTINGS=(UPDATER_PUBLIC_KEY UPDATER_PRIVATE_KEY UPDATER_PRIVATE_KEY_PASSWORD ANDROID_KEYSTORE_BASE64 ANDROID_KEYSTORE_PASSWORD)
readonly GARMIN_SETTINGS=(GARMIN_DEVELOPER_KEY_BASE64 GARMIN_USERNAME GARMIN_PASSWORD GARMIN_AGREEMENT_HASH)

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
problems=0

report_problem() {
  echo "::error::$*"
  problems=1
}

count_missing() {
  local name missing=0
  for name in "$@"; do
    if [ -z "${!name:-}" ]; then
      echo "missing  $name" >&2
      missing=$((missing + 1))
    else
      echo "set      $name" >&2
    fi
  done
  echo "$missing"
}

minisign_key_id() {
  base64 --decode | sed -n 2p | base64 --decode | od -An -tx1 -j2 -N8
}

check_updater_key() {
  echo test > "$WORK/file"
  if ! TAURI_SIGNING_PRIVATE_KEY="$UPDATER_PRIVATE_KEY" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$UPDATER_PRIVATE_KEY_PASSWORD" \
    pnpm --silent --filter @codename-run/client tauri signer sign --app-version 0.0.0 "$WORK/file" > /dev/null 2>&1; then
    report_problem "The update key and its password do not fit together."
  elif [ "$(minisign_key_id < "$WORK/file.sig")" != "$(minisign_key_id <<< "$UPDATER_PUBLIC_KEY")" ]; then
    report_problem "UPDATER_PUBLIC_KEY belongs to another key than UPDATER_PRIVATE_KEY."
  else
    echo "The update key works."
  fi
}

check_android_key() {
  base64 --decode <<< "$ANDROID_KEYSTORE_BASE64" > "$WORK/android.keystore"
  if keytool -list -keystore "$WORK/android.keystore" -storepass:env ANDROID_KEYSTORE_PASSWORD 2> /dev/null \
    | grep -q PrivateKeyEntry; then
    echo "The Android key works."
  else
    report_problem "The Android key and its password do not fit together."
  fi
}

check_garmin_key() {
  if base64 --decode <<< "$GARMIN_DEVELOPER_KEY_BASE64" | openssl pkcs8 -inform DER -nocrypt -out /dev/null 2> /dev/null; then
    echo "The Garmin developer key works."
  else
    report_problem "GARMIN_DEVELOPER_KEY_BASE64 is not a usable key."
  fi
}

missing_signing="$(count_missing "${SIGNING_SETTINGS[@]}")"
missing_garmin="$(count_missing "${GARMIN_SETTINGS[@]}")"

if [ "$missing_signing" -eq "${#SIGNING_SETTINGS[@]}" ]; then
  echo "::notice::The signing keys are not set up yet. See docs/features/releases.md."
elif [ "$missing_signing" -gt 0 ]; then
  report_problem "Some signing settings are missing. Run scripts/create-release-keys.sh again."
else
  check_updater_key
  check_android_key
fi
if [ "$missing_garmin" -gt 0 ]; then
  echo "::notice::The Garmin build is off, because some of its settings are missing."
fi
if [ -n "${GARMIN_DEVELOPER_KEY_BASE64:-}" ]; then
  check_garmin_key
fi
exit "$problems"
