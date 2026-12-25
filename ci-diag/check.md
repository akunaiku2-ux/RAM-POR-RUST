# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: 08efdb525a35663455abb47324ec466f982d282f
- waktu: 2026-12-25T11:53:36Z

```
32:error[E0277]: the trait bound `(dyn FfiEventListener + 'static): Lift<UniFfiTag>` is not satisfied
33-   --> crates/unimal-ffi/src/lib.rs:226:1
34-    |
35-226 | #[uniffi::export]
36-    | ^^^^^^^^^^^^^^^^^ the trait `Lift<UniFfiTag>` is not implemented for `(dyn FfiEventListener + 'static)`
37-    |
38-    = help: the following other types implement trait `Lift<UT>`:
39-              Box<T>
40-              Duration
41-              FfiError
42-              FfiEvent
--
51:error[E0277]: the size for values of type `dyn FfiEventListener` cannot be known at compilation time
52-   --> crates/unimal-ffi/src/lib.rs:246:42
53-    |
54-246 |     pub fn add_listener(&self, listener: Box<dyn FfiEventListener>) -> Result<u64, FfiError> {
55-    |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
56-    |
57-    = help: the trait `Sized` is not implemented for `dyn FfiEventListener`
58-help: the trait `uniffi::TypeId<UT>` is conditionally implemented for `Box<T>`
59-   --> /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/uniffi_core-0.32.2/src/ffi_converter_impls.rs:323:1
60-    |
61-323 | impl<UT, T: TypeId<UT>> TypeId<UT> for Box<T> {
--
67:error[E0277]: the trait bound `(dyn FfiEventListener + 'static): Lift<UniFfiTag>` is not satisfied
68-   --> crates/unimal-ffi/src/lib.rs:226:1
69-    |
70-226 | #[uniffi::export]
71-    | ^^^^^^^^^^^^^^^^^ the trait `Lift<UniFfiTag>` is not implemented for `(dyn FfiEventListener + 'static)`
72-    |
73-    = help: the following other types implement trait `Lift<UT>`:
74-              Arc<T>
75-              Box<T>
76-              Duration
77-              FfiError
--
87:error: could not compile `unimal-ffi` (lib test) due to 2 previous errors
88-warning: build failed, waiting for other jobs to finish...
89:error: could not compile `unimal-ffi` (lib) due to 2 previous errors
```

## Tail (80 baris terakhir)
```
   |             ----^^
   |             |
   |             help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

warning: `unimal-db` (lib) generated 1 warning (run `cargo fix --lib -p unimal-db` to apply 1 suggestion)
    Checking unimal-rama v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-rama)
    Checking unimal-portal v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-portal)
warning: `unimal-db` (lib test) generated 1 warning (1 duplicate)
    Checking unimal-core v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-core)
warning: unused variable: `db`
  --> crates/unimal-core/src/selfcheck.rs:28:17
   |
28 | fn sqlite_check(db: &Database) -> SelfCheckItem {
   |                 ^^ help: if this is intentional, prefix it with an underscore: `_db`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: `unimal-core` (lib) generated 1 warning (run `cargo fix --lib -p unimal-core` to apply 1 suggestion)
    Checking unimal-ffi v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-ffi)
warning: `unimal-core` (lib test) generated 1 warning (1 duplicate)
error[E0277]: the trait bound `(dyn FfiEventListener + 'static): Lift<UniFfiTag>` is not satisfied
   --> crates/unimal-ffi/src/lib.rs:226:1
    |
226 | #[uniffi::export]
    | ^^^^^^^^^^^^^^^^^ the trait `Lift<UniFfiTag>` is not implemented for `(dyn FfiEventListener + 'static)`
    |
    = help: the following other types implement trait `Lift<UT>`:
              Box<T>
              Duration
              FfiError
              FfiEvent
              FfiSelfCheckItem
              ForeignBytes
              HashMap<K, V>
              HashSet<T>
            and 16 others
    = note: required for `Box<(dyn FfiEventListener + 'static)>` to implement `Lift<UniFfiTag>`
    = note: this error originates in the attribute macro `uniffi::export` (in Nightly builds, run with -Z macro-backtrace for more info)

error[E0277]: the size for values of type `dyn FfiEventListener` cannot be known at compilation time
   --> crates/unimal-ffi/src/lib.rs:246:42
    |
246 |     pub fn add_listener(&self, listener: Box<dyn FfiEventListener>) -> Result<u64, FfiError> {
    |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `dyn FfiEventListener`
help: the trait `uniffi::TypeId<UT>` is conditionally implemented for `Box<T>`
   --> /home/runner/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/uniffi_core-0.32.2/src/ffi_converter_impls.rs:323:1
    |
323 | impl<UT, T: TypeId<UT>> TypeId<UT> for Box<T> {
    | ^^^^^^^^^-^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |          |
    |          unsatisfied requirement introduced here: `dyn FfiEventListener: Sized`
    = note: required for `Box<dyn FfiEventListener>` to implement `uniffi::TypeId<UniFfiTag>`

error[E0277]: the trait bound `(dyn FfiEventListener + 'static): Lift<UniFfiTag>` is not satisfied
   --> crates/unimal-ffi/src/lib.rs:226:1
    |
226 | #[uniffi::export]
    | ^^^^^^^^^^^^^^^^^ the trait `Lift<UniFfiTag>` is not implemented for `(dyn FfiEventListener + 'static)`
    |
    = help: the following other types implement trait `Lift<UT>`:
              Arc<T>
              Box<T>
              Duration
              FfiError
              FfiEvent
              FfiSelfCheckItem
              ForeignBytes
              HashMap<K, V>
            and 16 others
    = note: required for `Box<(dyn FfiEventListener + 'static)>` to implement `Lift<UniFfiTag>`
    = note: this error originates in the attribute macro `uniffi::export` (in Nightly builds, run with -Z macro-backtrace for more info)

For more information about this error, try `rustc --explain E0277`.
error: could not compile `unimal-ffi` (lib test) due to 2 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `unimal-ffi` (lib) due to 2 previous errors
```
