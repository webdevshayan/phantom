#!/usr/bin/env bash
# G1 vocabulary gate for this repository.
# Usage: bash gortex/vocab-scan.sh [directory, default: repo root]
# Scans markdown and yaml files for banned meta-talk words and for the
# typography the PR protocol forbids. The directory name agent-memory/ is
# owner-mandated and whitelisted as a path token.
set -uo pipefail
DIR="${1:-.}"
fail=0

report() { # $1 = label, $2 = extended regex
  local hits
  hits=$(grep -rnE "$2" "$DIR" --include="*.md" --include="*.yaml" 2>/dev/null \
    | grep -v "agent-memory" | head -10)
  if [[ -n "$hits" ]]; then
    echo "FAIL[$1]"; echo "$hits"; fail=1
  else
    echo "pass: $1"
  fi
}

report "banned-word: agent"  '[Aa]gent(s)?([^a-zA-Z]|$)'
report "banned-word: ai"     '\bAI\b|\bai\b'
report "banned-word: llm"    '\bLLM\b|\bllm\b|\bLLMs\b'
report "banned-word: system" '\b[Ss]ystem(s)?\b'
report "banned-word: prompt" '\b[Pp]rompt(s|ing|ed)?\b'
report "banned-word: tstack" '\btstack\b'
report "banned-word: qa"     '\bQA\b|\bqa\b'
report "banned-word: skill-router" 'skill router|Skill Router'
report "em-dash"   $'\u2014'
report "en-dash"   $'\u2013'
report "smart-quotes" $'\u201c|\u201d|\u2018|\u2019'

if [[ $fail -eq 1 ]]; then
  echo "G1: FAIL - rewrite the flagged lines"
  exit 1
fi
echo "G1: PASS - vocabulary clean in $DIR"
