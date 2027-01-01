#!/usr/bin/env bash
set -euo pipefail

# Build & test TakeoutFixer on macOS Apple Silicon (macOS 15+ recommended).
export PATH="$HOME/.blood/bin:$PATH"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR/takeoutfixer-blood"

echo "=== Blood version ==="
blood --version

echo "=== Check ==="
blood check --all-errors

echo "=== Unit & integration tests ==="
blood test --all-reaching

echo "=== Build native macOS binary ==="
blood build takeoutfixer_blood.main -o "$ROOT_DIR/platforms/macos/takeoutfixer-macos"
echo "Built: $ROOT_DIR/platforms/macos/takeoutfixer-macos"
