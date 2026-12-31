#!/usr/bin/env bash
set -euo pipefail

read -ra RETRY_DELAYS <<< "${RETRY_DELAYS_SECONDS:-60 180 300}"
readonly TEMPORARY_FAILURE='status code (429|502|503|504)|Too Many Requests|Read timed out|Connection reset'

log="$(mktemp)"
trap 'rm -f "${log}"' EXIT

for delay in "${RETRY_DELAYS[@]}"; do
  "$@" 2>&1 | tee "${log}" && exit 0
  grep -qE "${TEMPORARY_FAILURE}" "${log}" || exit 1
  echo "A download failed. Trying again in ${delay} seconds."
  sleep "${delay}"
done
"$@"
