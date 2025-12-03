#!/usr/bin/env bash
cd ./rustlib && CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc cargo build --target=x86_64-pc-windows-gnu --release
sleep 1
cd .. && x86_64-w64-mingw32-gcc ./csrc/test.c -L ./rustlib/target/x86_64-pc-windows-gnu/release -lrustlib -lws2_32 -luserenv -lbcrypt -lntdll -o ./build/windows/test.exe
sleep 1
cd ./rustlib && cargo clean && cd .. 