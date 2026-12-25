# Diagnostik CI (auto-generated, jangan diedit manual)

- commit: e76d06ba2c580fd279dfcb2ebf5892c20c499a3b
- waktu: 2026-12-25T11:47:12Z

```
```

## Tail (80 baris terakhir)
```
[1m[92m Downloading[0m crates ...
[1m[92m  Downloaded[0m cc v1.16.0
[1m[92m   Compiling[0m cc v1.16.0
[1m[92m    Checking[0m unimal-model v1.0.0 (/home/runner/work/RAM-POR-RUST/RAM-POR-RUST/rust/crates/unimal-model)
[1m[92m    Checking[0m parking_lot v0.12.5
[1m[92m    Checking[0m tower-http v0.6.11
[1m[92m    Checking[0m digest v0.10.7
[1m[92m    Checking[0m cookie_store v0.22.1
[1m[92m    Checking[0m hashlink v0.12.3
[1m[91merror[E0277][0m[1m: the trait bound `f64: Eq` is not satisfied[0m
   [1m[94m--> [0mcrates/unimal-model/src/lib.rs:438:5
    [1m[94m|[0m
[1m[94m431[0m [1m[94m|[0m #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    [1m[94m|[0m                                   [1m[94m--[0m [1m[94min this derive macro expansion[0m
[1m[94m...[0m
[1m[94m438[0m [1m[94m|[0m     pub score: f64,
    [1m[94m|[0m     [1m[91m^^^^^^^^^^^^^^[0m [1m[91mthe trait `Eq` is not implemented for `f64`[0m
    [1m[94m|[0m
    [1m[94m= [0m[1mhelp[0m: the following other types implement trait `Eq`:
              i128
              i16
              i32
              i64
              i8
              isize
              u128
              u16
            and 4 others
[1m[92mnote[0m: required by a bound in `std::cmp::AssertParamIsEq`
   [1m[94m--> [0m/rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/cmp.rs:395:0

[1m[92m    Checking[0m serde_spanned v1.1.3
[1m[92m    Checking[0m toml_datetime v1.1.3+spec-1.1.0
[1m[92m    Checking[0m fallible-streaming-iterator v0.1.9
[1m[92m    Checking[0m toml_writer v1.2.0+spec-1.1.0
[1m[92m    Checking[0m linux-raw-sys v0.12.1
[1m[92m    Checking[0m cpufeatures v0.2.17
[1m[92m   Compiling[0m autocfg v1.5.2
[1mFor more information about this error, try `rustc --explain E0277`.[0m
[1m[92m    Checking[0m fallible-iterator v0.3.0
[1m[91merror[0m: could not compile `unimal-model` (lib) due to 1 previous error
[1m[33mwarning[0m: build failed, waiting for other jobs to finish...
```
