#!/usr/bin/env bash
set -euo pipefail

# Build & test TakeoutFixer Blood core on Linux (x86-64 or arm64).
# Prerequisites: clang, lld, and Blood installed at ~/.blood/bin

export PATH="$HOME/.blood/bin:$PATH"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR/takeoutfixer-blood"

echo "=== Blood version ==="
blood --version

echo "=== Check ==="
blood check --all-errors

echo "=== Unit & integration tests ==="
blood test --all-reaching

echo "=== Build native Linux CLI binary ==="
blood build takeoutfixer_blood.main -o "$ROOT_DIR/platforms/linux/takeoutfixer-linux"
echo "Built: $ROOT_DIR/platforms/linux/takeoutfixer-linux"
