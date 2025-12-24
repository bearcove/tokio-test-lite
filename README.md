# tokio-test-lite

Lightweight `#[test]` attribute for async tokio tests — without `syn`.

## Why?

`tokio-macros` pulls in `syn`, which adds significant compile time. This crate provides a minimal `#[test]` attribute macro using only `quote` and `proc_macro2`.

## Usage

```rust
#[tokio_test_lite::test]
async fn my_test() {
    let result = some_async_fn().await;
    assert_eq!(result, expected);
}
```

Each test creates its own single-threaded tokio runtime with all features enabled.

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
