#!/usr/bin/env bash
# G2 security gate for this repository: scan a directory for
# credential-shaped strings. Prints only file:line and the pattern name,
# never the matched material itself.
# Usage: bash gortex/secret-scan.sh [directory, default: repo root]
set -uo pipefail
DIR="${1:-.}"
fail=0

scan() { # $1 = extended regex, $2 = label
  local hits
  hits=$(grep -rnEI "$1" "$DIR" 2>/dev/null | sed -E "s/(${1}).*/<redacted: ${2}>/" | head -10)
  if [[ -n "$hits" ]]; then
    echo "FAIL[$2]"; echo "$hits"; fail=1
  else
    echo "pass: $2"
  fi
}

scan 'ghp_[A-Za-z0-9]{20,}' 'GitHub PAT classic'
scan 'github_pat_[A-Za-z0-9_]{20,}' 'GitHub fine-grained PAT'
scan 'AKIA[0-9A-Z]{16}' 'AWS access key'
scan '-----BEGIN [A-Z ]*PRIVATE KEY-----' 'private key block'
scan 'Authorization: *(Bearer|Basic) +[A-Za-z0-9._-]{15,}' 'auth header with embedded credential'
scan '(sk|pk)-[A-Za-z0-9]{20,}' 'API key prefix'
scan '(password|passwd|pwd) *[:=] *["'"'"']?[A-Za-z0-9!@#$%^&*]{8,}' 'embedded password'
scan '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+:[A-Za-z0-9!@#$%^&*]{8,}@' 'URL-embedded credentials'

if [[ $fail -eq 1 ]]; then
  echo "G2: FAIL - remove the material, rotate any exposed credential, record an episode"
  exit 1
fi
echo "G2: PASS - no credential-shaped strings in $DIR"
