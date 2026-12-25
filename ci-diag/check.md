# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: 8973de3c7468d257dfa4591b121d731103d41199
- waktu: 2026-12-25T11:57:28Z

```
```

## Tail (80 baris terakhir)
```
    Checking unimal-model v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-model)
    Checking unimal-net v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-net)
    Checking uniffi-bindgen v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/uniffi-bindgen)
    Checking unimal-db v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-db)
    Checking unimal-academic v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-academic)
warning: variable does not need to be mutable
  --> crates/unimal-db/src/store.rs:82:13
   |
82 |         let mut db = Self {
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

warning: `unimal-core` (lib test) generated 1 warning (run `cargo fix --lib -p unimal-core --tests` to apply 1 suggestion)
warning: `unimal-core` (lib) generated 1 warning (1 duplicate)
    Checking unimal-ffi v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-ffi)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.16s
```
