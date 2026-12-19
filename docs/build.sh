#!/usr/bin/env bash
set -euo pipefail

output_dir="${1:?Informe o diretório de saída da documentação}"
python3 -m sphinx -b html -W --keep-going docs "$output_dir"

rustdoc_target="${CARGO_TARGET_DIR:-target}"
cargo doc --locked --no-deps --jobs 5 --target-dir "$rustdoc_target"
mkdir -p "$output_dir/rustdoc"
cp -R "$rustdoc_target/doc/." "$output_dir/rustdoc/"
