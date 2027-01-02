#!/usr/bin/env bash
set -euo pipefail

SCRIPTS="$(cd "$(dirname "$0")" && pwd)"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

export CODENAME_RUN_KEYS="$SANDBOX/keys"
export SAVED="$SANDBOX/saved"
mkdir -p "$SANDBOX/bin" "$SAVED/secret" "$SAVED/variable"

cat > "$SANDBOX/bin/gh" <<'FAKE_GH'
#!/usr/bin/env bash
case "$1 $2" in
  "auth status") ;;
  "secret list") ls "$SAVED/secret" ;;
  "secret set" | "variable set") cat > "$SAVED/$1/$3" ;;
  *) exit 1 ;;
esac
FAKE_GH
printf '#!/usr/bin/env bash\n' > "$SANDBOX/bin/open"
chmod +x "$SANDBOX/bin/gh" "$SANDBOX/bin/open"
export PATH="$SANDBOX/bin:$PATH"

fail() {
  echo "FAILED: $*" >&2
  exit 1
}

create_keys() {
  "$SCRIPTS/create-release-keys.sh" > "$SANDBOX/output" 2>&1
}

key_checksums() {
  cat "$CODENAME_RUN_KEYS"/* | openssl dgst -sha256
}

printf 'accept\nrunner@example.com\npass word\n' | create_keys || { cat "$SANDBOX/output"; fail "first run"; }
for secret in "$SAVED"/secret/*; do
  if grep -qF "$(head -n 1 "$secret")" "$SANDBOX/output"; then
    fail "the output shows $(basename "$secret")"
  fi
done
[ "$(cat "$SAVED/secret/GARMIN_PASSWORD")" = "pass word" ] || fail "the Garmin password changed"

openssl base64 -d -A < <(tr -d '\n' < "$SAVED/secret/ANDROID_KEYSTORE_BASE64") > "$SANDBOX/android.keystore"
keytool -list -keystore "$SANDBOX/android.keystore" -storepass "$(cat "$SAVED/secret/ANDROID_KEYSTORE_PASSWORD")" \
  | grep -q 'codename-run.*PrivateKeyEntry' || fail "Java cannot read the Android key"
openssl base64 -d -A < <(tr -d '\n' < "$SAVED/secret/GARMIN_DEVELOPER_KEY_BASE64") \
  | openssl pkcs8 -nocrypt -inform DER -out /dev/null || fail "the Garmin key is not PKCS8"
base64 -d < "$SAVED/variable/UPDATER_PUBLIC_KEY" | grep -q 'minisign public key' || fail "the update key is not readable"

checksums="$(key_checksums)"
echo | create_keys || fail "second run"
[ "$(key_checksums)" = "$checksums" ] || fail "the second run changed the keys"

rm "$CODENAME_RUN_KEYS/android.keystore"
if echo | create_keys; then
  fail "a lost key was replaced"
fi
grep -q 'Copy your backup' "$SANDBOX/output" || fail "no hint about the backup"

echo "The key script works."
