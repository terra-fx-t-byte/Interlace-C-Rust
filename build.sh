#!/usr/bin/env bash
cd ./rustlib && cargo build --release
cd .. && clang ./csrc/test.c -L ./rustlib/target/release -lrustlib -o ./build/linux/test
cd ./rustlib && cargo clean && cd ..