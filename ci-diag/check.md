# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: 1f4f50c1af2f130f3f79498aa86d12b593680948
- waktu: 2026-12-25T11:49:24Z

```
99:error[E0599]: no method named `read` found for mutable reference `&mut R` in the current scope
100-    --> crates/unimal-net/src/limits.rs:25:14
101-     |
102-  24 |         let read = reader
103-  25 |             .read(&mut chunk)
104-     |              ^^^^
105-     |
106-     = help: items from traits can only be used if the trait is in scope
107-help: there is a method `read_i8` with a similar name, but with different arguments
108-    --> /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.55.0/src/io/util/async_read_ext.rs:30:17
109-     |
--
131:error: could not compile `unimal-net` (lib) due to 1 previous error; 1 warning emitted
132-warning: build failed, waiting for other jobs to finish...
133-    Checking futures-io v0.3.34
134-    Checking ego-tree v0.11.1
135-    Checking anstyle v1.0.15
136-    Checking clap_lex v1.1.2
137-    Checking strsim v0.11.1
138-    Checking scraper v0.29.0
139-    Checking clap_builder v4.6.10
140-    Checking uniffi_udl v0.32.2
141-    Checking async-compat v0.2.7
--
153:error: could not compile `unimal-net` (lib test) due to 1 previous error; 1 warning emitted
154-    Checking uniffi_bindgen v0.32.2
155-warning: `unimal-db` (lib test) generated 1 warning (1 duplicate)
156-    Checking clap v4.6.10
157-    Checking uniffi v0.32.2
158-    Checking uniffi-bindgen v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/uniffi-bindgen)
159-warning: unused dependency `thiserror`
160-  --> crates/unimal-model/Cargo.toml:11:1
161-   |
162-11 | thiserror = "2.0.24"
163-   | ^^^^^^^^^^^^^^^^^^^^
```

## Tail (80 baris terakhir)
```
   Compiling toml_parser v1.1.7+spec-1.1.0
    Checking semver v1.0.28
    Checking unimal-net v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-net)
warning: use of deprecated function `rustls::crypto::ring::default_provider`: no support for post-quantum algorithms
  --> crates/unimal-net/src/tls.rs:19:51
   |
19 |     let provider = Arc::new(rustls::crypto::ring::default_provider());
   |                                                   ^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

error[E0599]: no method named `read` found for mutable reference `&mut R` in the current scope
    --> crates/unimal-net/src/limits.rs:25:14
     |
  24 |         let read = reader
  25 |             .read(&mut chunk)
     |              ^^^^
     |
     = help: items from traits can only be used if the trait is in scope
help: there is a method `read_i8` with a similar name, but with different arguments
    --> /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.55.0/src/io/util/async_read_ext.rs:30:17
     |
  30 |                   fn $name(&mut self) -> $($fut)*<&mut Self> where Self: Unpin {
     |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
...
 331 | /         read_impl! {
 332 | |             /// Reads an unsigned 8 bit integer from the underlying reader.
 333 | |             ///
 334 | |             /// Equivalent to:
...    |
1304 | |             fn read_f64_le(&mut self) -> ReadF64Le;
1305 | |         }
     | |_________- in this macro invocation
     = note: this error originates in the macro `read_impl` (in Nightly builds, run with -Z macro-backtrace for more info)
help: trait `AsyncReadExt` which provides `read` is implemented but not in scope; perhaps you want to import it
     |
   3 + use tokio::io::AsyncReadExt;
     |

    Checking cargo-platform v0.3.5
For more information about this error, try `rustc --explain E0599`.
    Checking plain v0.2.3
warning: `unimal-net` (lib) generated 1 warning
error: could not compile `unimal-net` (lib) due to 1 previous error; 1 warning emitted
warning: build failed, waiting for other jobs to finish...
    Checking futures-io v0.3.34
    Checking ego-tree v0.11.1
    Checking anstyle v1.0.15
    Checking clap_lex v1.1.2
    Checking strsim v0.11.1
    Checking scraper v0.29.0
    Checking clap_builder v4.6.10
    Checking uniffi_udl v0.32.2
    Checking async-compat v0.2.7
    Checking cargo_metadata v0.23.1
    Checking goblin v0.8.2
    Checking regex v1.13.2
    Checking askama v0.16.1
   Compiling clap_derive v4.6.9
    Checking quick-xml v0.38.4
    Checking static_assertions v1.1.0
    Checking uniffi_core v0.32.2
   Compiling uniffi_macros v0.32.2
    Checking unimal-academic v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-academic)
warning: `unimal-net` (lib test) generated 1 warning (1 duplicate)
error: could not compile `unimal-net` (lib test) due to 1 previous error; 1 warning emitted
    Checking uniffi_bindgen v0.32.2
warning: `unimal-db` (lib test) generated 1 warning (1 duplicate)
    Checking clap v4.6.10
    Checking uniffi v0.32.2
    Checking uniffi-bindgen v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/uniffi-bindgen)
warning: unused dependency `thiserror`
  --> crates/unimal-model/Cargo.toml:11:1
   |
11 | thiserror = "2.0.24"
   | ^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `thiserror`
warning: `unimal-model` (manifest) generated 1 warning
```
