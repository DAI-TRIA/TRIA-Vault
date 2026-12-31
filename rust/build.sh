#!/bin/sh
set -eu
cd "$(dirname "$0")"
rustc --edition=2021 -Dwarnings --test main.rs -o ./test6n
./test6n
rm ./test6n
rustc --edition=2021 -Dwarnings -C opt-level=z -C lto=fat -C codegen-units=1 -C panic=abort -C strip=symbols main.rs -o vault6n
