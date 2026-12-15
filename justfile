# The empty default uses whatever cargo is already active, which can come from the nix shell or
# rustup default
#
# - Nix: `nix develop .#nightly -c just check` (or `.#msrv`, or nothing for default pinned)
# - rustup: `just toolchain=nightly check` (or `toolchain=1.86`, etc.)
toolchain := ""
cargo := if toolchain == "" { "cargo" } else { "cargo +" + toolchain }
rustc := if toolchain == "" { "rustc" } else { "rustc +" + toolchain }

alias c := check
alias t := test

quick:
  {{cargo}} fmt
  {{cargo}} clippy --all --all-targets --all-features -- -D clippy::all

fix *ARGS:
  {{cargo}} clippy --fix --all --all-targets --all-features {{ARGS}} -- -D clippy::all

fmt:
  {{cargo}} sort -w
  {{cargo}} fmt

check:
  {{cargo}} check
  {{cargo}} clippy --all --all-targets -- -D clippy::all

test *ARGS:
  {{cargo}} nextest run --all-features {{ARGS}}

test_all:
  {{cargo}} sort -cw
  {{cargo}} doc --no-deps --all-features
  {{cargo}} nextest run
  {{cargo}} nextest run --all-features
  {{cargo}} machete

miri *ARGS:
  MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-strict-provenance" {{cargo}} miri test --all-features {{ARGS}}

bench *ARGS:
  {{cargo}} bench -p testcrate --features=alloc {{ARGS}}

doc *ARGS:
  {{cargo}} doc --open {{ARGS}}

coverage:
  {{cargo}} llvm-cov clean --workspace
  {{cargo}} llvm-cov --no-report --branch nextest
  mkdir -p target/llvm-cov
  {{cargo}} llvm-cov report --branch --lcov --output-path target/llvm-cov/lcov.info --ignore-filename-regex '(testcrate|no_std_test)/'
  {{cargo}} llvm-cov report --branch --html --ignore-filename-regex '(testcrate|no_std_test)/'

clean:
  {{cargo}} clean

# Print the nix shell's PATH and then the rust-analyzer path (run this within the desired
# nix shell), for VSCode for instance you can add this to get rust-analyzer to work consistently:
# `"rust-analyzer.cargo.extraEnv": {"NIX_PROFILES": "/nix/var/nix/profiles/default ${userHome}/.nix-profile",
# "PATH": "<output of printenv PATH>"},
# "rust-analyzer.server.extraEnv": <copy the same value as "rust-analyzer.cargo.extraEnv">,
# "rust-analyzer.server.path": "<output of command -v rust-analyzer>",`
ra_path:
  printenv PATH
  command -v rust-analyzer

# equivalent to `rustup doc`
std_doc:
  xdg-open "$({{rustc}} --print sysroot)/share/doc/rust/html/index.html"
