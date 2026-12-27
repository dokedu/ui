#!/usr/bin/env bash
# Everything that must pass before a change lands: format, build, lints, tests, and the guardrails.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== fmt"
cargo fmt --all --check

echo "== clippy (everything except the deliberate violations)"
cargo clippy --locked --workspace --exclude violations --all-targets -- -D warnings

echo "== tests (unit, headless UI, doc tests including compile-fail guardrails)"
cargo test --locked --workspace --exclude violations

echo "== guardrails reject every violation in apps/violations"
output=$(cargo clippy --locked -p violations 2>&1 || true)
expected=(
  "disallowed method \`gpui::div\`"
  "disallowed method \`gpui::Styled::bg\`"
  "disallowed method \`gpui::rgb\`"
  "disallowed method \`gpui::Styled::text_color\`"
  "disallowed method \`gpui::hsla\`"
  "disallowed method \`gpui::Styled::rounded\`"
  "\`allow\` attribute without specifying a reason"
)
missing=0
for message in "${expected[@]}"; do
  if ! grep -qF "$message" <<<"$output"; then
    echo "not rejected: $message"
    missing=1
  fi
done
if [[ $missing -ne 0 ]]; then
  echo "$output" | tail -40
  exit 1
fi
echo "all ${#expected[@]} violations rejected"
