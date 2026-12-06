use tests_build::tokio;

#[tokio::main]
async fn missing_semicolon_or_return_type() {
    Ok(())
}

#[tokio::main]
async fn missing_return_type() {
    return Ok(());
}

#[tokio::main]
async fn extra_semicolon() -> Result<(), ()> {
    Ok(());
}

// https://github.com/tokio-rs/tokio/issues/6306
#[tokio::main]
async fn extra_semicolon_with_try_operator() -> Result<(), ()> {
    Ok(())?;
    Ok(());
}

// https://github.com/tokio-rs/tokio/issues/6930#issuecomment-2572502517
#[tokio::main]
async fn question_mark_operator_with_invalid_option() -> Option<()> {
    None?;
}

// https://github.com/tokio-rs/tokio/issues/6930#issuecomment-2572502517
#[tokio::main]
async fn question_mark_operator_with_invalid_result() -> Result<(), ()> {
    Ok(())?;
}

// https://github.com/tokio-rs/tokio/issues/4635
#[allow(redundant_semicolons)]
#[rustfmt::skip]
#[tokio::main]
async fn issue_4635() {
    return 1;
    ;
}

fn main() {}
