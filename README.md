# 1.94.0-nightly 2025-12-29

[async-drop-stack-overflow-repro]$ rustup show -v
Default host: aarch64-unknown-linux-gnu
rustup home:  /home/opc/.rustup

installed toolchains
--------------------
stable-aarch64-unknown-linux-gnu (default)
  rustc 1.91.1 (ed61e7d7e 2025-11-07)
  path: /home/opc/.rustup/toolchains/stable-aarch64-unknown-linux-gnu

nightly-aarch64-unknown-linux-gnu
  rustc 1.94.0-nightly (56f24e00c 2025-12-29)
  path: /home/opc/.rustup/toolchains/nightly-aarch64-unknown-linux-gnu

active toolchain
----------------
no active toolchain



# stack size 8192

[opc@code-server-instance-hostname async-drop-stack-overflow-repro]$ ulimit -a
core file size          (blocks, -c) unlimited
data seg size           (kbytes, -d) unlimited
scheduling priority             (-e) 0
file size               (blocks, -f) unlimited
pending signals                 (-i) 47679
max locked memory       (kbytes, -l) 64
max memory size         (kbytes, -m) unlimited
open files                      (-n) 262144
pipe size            (512 bytes, -p) 8
POSIX message queues     (bytes, -q) 819200
real-time priority              (-r) 0
stack size              (kbytes, -s) 8192
cpu time               (seconds, -t) unlimited
max user processes              (-u) 47679
virtual memory          (kbytes, -v) unlimited
file locks                      (-x) unlimited

# run

   Compiling async-drop-stack-overflow-repro v0.1.0 (/home/opc/projects/verified_opinions/async-drop-stack-overflow-repro)
warning: the feature `async_drop` is incomplete and may not be safe to use and/or cause compiler crashes
 --> src/main.rs:1:12
  |
1 | #![feature(async_drop)]
  |            ^^^^^^^^^^
  |
  = note: see issue #126482 <https://github.com/rust-lang/rust/issues/126482> for more information
  = note: `#[warn(incomplete_features)]` on by default

warning: `async-drop-stack-overflow-repro` (bin "async-drop-stack-overflow-repro") generated 1 warning
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.65s
     Running `/mnt/vol/.cargo/target/debug/async-drop-stack-overflow-repro`
1889328 (1845 KB)

thread 'main' (3358520) has overflowed its stack
fatal runtime error: stack overflow, aborting
