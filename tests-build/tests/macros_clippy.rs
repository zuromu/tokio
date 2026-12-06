#[cfg(feature = "full")]
#[tokio::test]
async fn test_with_semicolon_without_return_type() {
    #![deny(clippy::semicolon_if_nothing_returned)]

    dbg!(0);
}

#[cfg(feature = "full")]
#[tokio::test]
async fn test_items_at_top_with_return_type() -> Result<(), ()> {
    #![deny(clippy::items_after_statements, clippy::pedantic)]

    struct Local;
    let _ = Local;
    Ok(())
}
