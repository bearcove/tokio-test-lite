//! Integration tests for tokio-test-lite

use tokio_test_lite::test;

#[test]
async fn basic_async_test() {
    assert_eq!(2 + 2, 4);
}

#[test]
async fn test_with_await() {
    let result = async { 42 }.await;
    assert_eq!(result, 42);
}

#[test]
async fn test_tokio_sleep() {
    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
}

#[test]
async fn test_tokio_channel() {
    let (tx, rx) = tokio::sync::oneshot::channel();
    tx.send(123).unwrap();
    assert_eq!(rx.await.unwrap(), 123);
}

#[test]
async fn test_spawned_task() {
    let handle = tokio::spawn(async { 99 });
    assert_eq!(handle.await.unwrap(), 99);
}

#[test]
async fn test_result_ok() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(2 + 2, 4);
    Ok(())
}

#[test]
async fn test_result_with_await() -> Result<(), String> {
    let result = async { 42 }.await;
    if result == 42 {
        Ok(())
    } else {
        Err("Expected 42".to_string())
    }
}

#[test]
async fn test_result_with_tokio_ops() -> Result<(), Box<dyn std::error::Error>> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    tx.send(123).map_err(|_| "Failed to send")?;
    let value = rx.await?;
    assert_eq!(value, 123);
    Ok(())
}
