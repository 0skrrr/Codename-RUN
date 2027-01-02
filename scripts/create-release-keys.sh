#!/usr/bin/env bash
set -euo pipefail
umask 077

readonly REPOSITORY="0skrrr/Codename-RUN"
readonly KEYS="${CODENAME_RUN_KEYS:-$HOME/codename-run-keys}"
readonly GH_VERSION="2.108.0"
readonly GH_SHA256_ARM64="1d64e18a3b08c9c22109179b4c7e71efee59851afdcf36a67f0dbedbb77dc509"
readonly GH_SHA256_X86_64="6cbee34b495083414c5d24539741b1cd0628ac96f8ee1007ca205f1a4a3f50c4"
readonly TAURI_VERSION="2.13.1"
readonly TAURI_SHA256_ARM64="226c0e0983c7f94df459997f673a8a118c63771b0175f6acf5a21b9307f2f468"
readonly TAURI_SHA256_X86_64="e6e9fbb485e76150007e0977da7739195d1ff001b1eb9d0c59449871db4f9bc7"
readonly GARMIN_AGREEMENT_URL="https://developer.garmin.com/downloads/connect-iq/sdks/agreement.html"
readonly GARMIN_AGREEMENT_HASH="CC737BBBA104D7740D5BBCF27D0F6382"
readonly ANDROID_CERTIFICATE_DAYS=10950

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

say() {
  printf '\n%s\n' "$*"
}

fail() {
  printf '\nStopped: %s\n' "$*" >&2
  exit 1
}

download_tool() {
  local url="$1" sha256="$2" folder="$3"
  curl -fsSL --proto '=https' -o "$WORK/download.zip" "$url"
  printf '%s  %s\n' "$sha256" "$WORK/download.zip" | shasum -a 256 -c - > /dev/null \
    || fail "the download from $url is not the expected file."
  unzip -q "$WORK/download.zip" -d "$WORK/$folder"
  rm "$WORK/download.zip"
}

provide_tools() {
  local gh_arch="amd64" gh_sha256="$GH_SHA256_X86_64"
  local tauri_arch="x86_64" tauri_sha256="$TAURI_SHA256_X86_64"
  if [ "$(uname -m)" = arm64 ]; then
    gh_arch="arm64" gh_sha256="$GH_SHA256_ARM64"
    tauri_arch="aarch64" tauri_sha256="$TAURI_SHA256_ARM64"
  fi
  if ! command -v gh > /dev/null; then
    [ "$(uname -s)" = Darwin ] || fail "install the GitHub CLI (gh) first."
    say "Downloading GitHub's command line tool"
    local gh_name="gh_${GH_VERSION}_macOS_${gh_arch}"
    download_tool "https://github.com/cli/cli/releases/download/v$GH_VERSION/$gh_name.zip" "$gh_sha256" gh
    PATH="$WORK/gh/$gh_name/bin:$PATH"
  fi
  if ! command -v cargo-tauri > /dev/null; then
    [ "$(uname -s)" = Darwin ] || fail "install cargo-tauri first."
    say "Downloading the tool that makes the update key"
    download_tool "https://github.com/tauri-apps/tauri/releases/download/tauri-cli-v$TAURI_VERSION/cargo-tauri-$tauri_arch-apple-darwin.zip" "$tauri_sha256" tauri
    PATH="$WORK/tauri:$PATH"
  fi
}

sign_in_to_github() {
  if ! gh auth status --hostname github.com > /dev/null 2>&1; then
    say "Sign in to GitHub in the browser window that opens"
    gh auth login --hostname github.com --git-protocol https --web
  fi
  gh secret list --repo "$REPOSITORY" --json name --jq '.[].name' > "$WORK/secrets" \
    || fail "this GitHub account cannot manage the secrets of $REPOSITORY."
}

is_saved_on_github() {
  grep -qx "$1" "$WORK/secrets"
}

refuse_to_replace() {
  local file="$1" secret="$2"
  if [ ! -s "$KEYS/$file" ] && is_saved_on_github "$secret"; then
    fail "GitHub already has $secret, but $KEYS/$file is missing.
A new key would stop installed apps from updating. Copy your backup into $KEYS and run this again."
  fi
}

create_password() {
  [ -s "$KEYS/$1" ] && return
  openssl rand -hex 24 | tr -d '\n' > "$WORK/password"
  mv "$WORK/password" "$KEYS/$1"
}

create_updater_key() {
  [ -s "$KEYS/updater.key" ] && return
  create_password updater-password.txt
  cargo-tauri signer generate --ci --password "$(cat "$KEYS/updater-password.txt")" \
    --write-keys "$WORK/updater.key" > /dev/null 2>&1 || fail "the update key could not be made."
  mv "$WORK/updater.key.pub" "$KEYS/updater.key.pub"
  mv "$WORK/updater.key" "$KEYS/updater.key"
}

create_android_key() {
  [ -s "$KEYS/android.keystore" ] && return
  create_password android-password.txt
  openssl req -x509 -newkey rsa:4096 -sha256 -nodes -days "$ANDROID_CERTIFICATE_DAYS" \
    -subj "/CN=Codename RUN" -keyout "$WORK/android.key" -out "$WORK/android.crt" 2> /dev/null
  openssl pkcs12 -export -name codename-run -inkey "$WORK/android.key" -in "$WORK/android.crt" \
    -keypbe PBE-SHA1-3DES -certpbe PBE-SHA1-3DES \
    -passout "file:$KEYS/android-password.txt" -out "$WORK/android.keystore"
  mv "$WORK/android.keystore" "$KEYS/android.keystore"
}

create_garmin_key() {
  [ -s "$KEYS/garmin.der" ] && return
  openssl genrsa -out "$WORK/garmin.pem" 4096 2> /dev/null
  openssl pkcs8 -topk8 -nocrypt -in "$WORK/garmin.pem" -outform DER -out "$WORK/garmin.der"
  mv "$WORK/garmin.der" "$KEYS/garmin.der"
}

create_keys() {
  refuse_to_replace updater.key UPDATER_PRIVATE_KEY
  refuse_to_replace android.keystore ANDROID_KEYSTORE_BASE64
  refuse_to_replace garmin.der GARMIN_DEVELOPER_KEY_BASE64
  say "Creating the keys in $KEYS"
  mkdir -p "$KEYS"
  chmod 700 "$KEYS"
  create_updater_key
  create_android_key
  create_garmin_key
}

save_secret() {
  gh secret set "$1" --repo "$REPOSITORY" > /dev/null || fail "GitHub did not accept $1."
  echo "  saved $1"
}

save_variable() {
  gh variable set "$1" --repo "$REPOSITORY" > /dev/null || fail "GitHub did not accept $1."
  echo "  saved $1"
}

save_keys() {
  say "Saving them as GitHub secrets"
  save_secret UPDATER_PRIVATE_KEY < "$KEYS/updater.key"
  save_secret UPDATER_PRIVATE_KEY_PASSWORD < "$KEYS/updater-password.txt"
  save_variable UPDATER_PUBLIC_KEY < "$KEYS/updater.key.pub"
  base64 < "$KEYS/android.keystore" | save_secret ANDROID_KEYSTORE_BASE64
  save_secret ANDROID_KEYSTORE_PASSWORD < "$KEYS/android-password.txt"
  base64 < "$KEYS/garmin.der" | save_secret GARMIN_DEVELOPER_KEY_BASE64
}

save_garmin_login() {
  local answer email password
  say "Garmin watch app"
  echo "Use a separate Garmin account without two-step verification, not your personal one."
  echo "Garmin's licence: $GARMIN_AGREEMENT_URL"
  printf 'Type "accept" if you have read and accept it, or press Return to do Garmin later: '
  read -r answer
  if [ "$answer" != accept ]; then
    echo "Skipped. Run this command again when the Garmin account is ready."
    return
  fi
  printf 'Garmin account email: '
  read -r email
  printf 'Garmin password (nothing shows while you type): '
  read -rs password
  echo
  if [ -z "$email" ] || [ -z "$password" ]; then
    echo "Skipped, because the email or password was empty. Run this command again to add them."
    return
  fi
  printf '%s' "$email" | save_secret GARMIN_USERNAME
  printf '%s' "$password" | save_secret GARMIN_PASSWORD
  printf '%s' "$GARMIN_AGREEMENT_HASH" | save_variable GARMIN_AGREEMENT_HASH
}

finish() {
  say "Done. One thing left: back up the folder $KEYS"
  echo "Copy it to a password manager or a USB stick, and never send it to anyone."
  echo "If the keys are lost, installed apps can no longer update."
  if command -v open > /dev/null; then
    open "$KEYS" || true
  fi
}

provide_tools
sign_in_to_github
create_keys
save_keys
save_garmin_login
finish
