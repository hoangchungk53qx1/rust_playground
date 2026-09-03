#!/usr/bin/env bash
# Biên dịch và chạy MỘT file chương độc lập, không qua cargo.
#   ./chay.sh src/chapters/c01_basics.rs
#   ./chay.sh 1                          (viết tắt: theo số chương)
set -euo pipefail

arg="${1:?Dùng: ./chay.sh <file.rs | số chương>}"

if [[ "$arg" =~ ^[0-9]+$ ]]; then
    file=$(ls src/chapters/c$(printf '%02d' "$arg")_*.rs 2>/dev/null | head -1)
    [[ -n "$file" ]] || { echo "Không có chương $arg"; exit 1; }
else
    file="$arg"
fi

out=$(mktemp -d)/$(basename "${file%.rs}")
# --edition 2024 phải khớp với edition trong Cargo.toml
rustc --edition 2024 -o "$out" "$file"
echo "--- chạy $file ---"
"$out"
