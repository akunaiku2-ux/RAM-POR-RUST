# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: 584fec54ffc3706d724abf5585732319ee23088b
- waktu: 2026-12-25T12:27:56Z
- status: check=101 clippy=101 test=101

## Clippy (-D warnings)
```
error[E0308]: mismatched types
   --> crates/unimal-rama/src/parser.rs:720:57
    |
720 | ...                   String::from_utf8_lossy(raw)
    |                       ----------------------- ^^^ expected `&[u8]`, found `&str`
    |                       |
    |                       arguments to this function are incorrect
    |
    = note: expected reference `&[u8]`
               found reference `&str`
note: associated function defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/string.rs:628:11

--
error: could not compile `unimal-rama` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `unimal-rama` (lib test) due to 1 previous error
    Checking unimal-model v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-model)
    Checking unimal-net v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-net)
    Checking uniffi-bindgen v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/uniffi-bindgen)
    Checking unimal-db v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-db)
    Checking unimal-academic v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-academic)
    Checking unimal-rama v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-rama)
    Checking unimal-portal v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-portal)
error[E0308]: mismatched types
   --> crates/unimal-rama/src/parser.rs:720:57
    |
720 | ...                   String::from_utf8_lossy(raw)
    |                       ----------------------- ^^^ expected `&[u8]`, found `&str`
    |                       |
    |                       arguments to this function are incorrect
    |
    = note: expected reference `&[u8]`
               found reference `&str`
note: associated function defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/string.rs:628:11

For more information about this error, try `rustc --explain E0308`.
error: could not compile `unimal-rama` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `unimal-rama` (lib test) due to 1 previous error
```

## Test (ringkas)
```
error[E0308]: mismatched types
   --> crates/unimal-rama/src/parser.rs:720:57
    |
720 | ...                   String::from_utf8_lossy(raw)
    |                       ----------------------- ^^^ expected `&[u8]`, found `&str`
    |                       |
    |                       arguments to this function are incorrect
    |
    = note: expected reference `&[u8]`
--
error: could not compile `unimal-rama` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
warning: unused dependency `serde_json`
  --> crates/unimal-model/Cargo.toml:10:1
   |
10 | serde_json = "1.0.157"
   | ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `warn` by default
```

## Sisa error check
```
error[E0308]: mismatched types
   --> crates/unimal-rama/src/parser.rs:720:57
    |
720 | ...                   String::from_utf8_lossy(raw)
    |                       ----------------------- ^^^ expected `&[u8]`, found `&str`
    |                       |
    |                       arguments to this function are incorrect
    |
    = note: expected reference `&[u8]`
               found reference `&str`
note: associated function defined here
--
error: could not compile `unimal-rama` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `unimal-rama` (lib test) due to 1 previous error
```

## Tail test
```
   Compiling uniffi_pipeline v0.32.2
   Compiling aho-corasick v1.1.5
   Compiling smawk v0.3.3
   Compiling regex-syntax v0.8.12
   Compiling askama_derive v0.16.1
   Compiling weedle2 v5.0.0
   Compiling textwrap v0.16.4
   Compiling regex-automata v0.4.19
   Compiling scroll v0.12.0
   Compiling fs-err v3.3.3
   Compiling uniffi_meta v0.32.2
   Compiling askama_macros v0.16.1
   Compiling camino v1.2.6
   Compiling unimal-portal v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-portal)
   Compiling unimal-rama v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-rama)
error[E0308]: mismatched types
   --> crates/unimal-rama/src/parser.rs:720:57
    |
720 | ...                   String::from_utf8_lossy(raw)
    |                       ----------------------- ^^^ expected `&[u8]`, found `&str`
    |                       |
    |                       arguments to this function are incorrect
    |
    = note: expected reference `&[u8]`
               found reference `&str`
note: associated function defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/string.rs:628:11

For more information about this error, try `rustc --explain E0308`.
error: could not compile `unimal-rama` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
warning: unused dependency `serde_json`
  --> crates/unimal-model/Cargo.toml:10:1
   |
10 | serde_json = "1.0.157"
   | ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `serde_json`
warning: `unimal-model` (manifest) generated 1 warning
```
