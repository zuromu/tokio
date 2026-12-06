#![deny(warnings, unused_braces, unused_qualifications)]
#![forbid(unreachable_code)]

use tests_build::tokio;

// https://github.com/tokio-rs/tokio/issues/6930
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if true {
        Ok(())
    } else {
        Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "request failed",
        )))
    }
}

#[tokio::main]
pub async fn early_return_coercion(fail: bool) -> Result<(), Box<dyn std::error::Error>> {
    if fail {
        return Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "request failed",
        )));
    }
    Ok(())
}

#[tokio::test]
async fn test_return_coercion() -> Result<(), Box<dyn std::error::Error>> {
    if true {
        Ok(())
    } else {
        Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            "request failed",
        )))
    }
}

#[rustfmt::skip]
#[tokio::main]
pub async fn one_line_with_return_type() -> Result<(), ()> { Ok(()) }

#[tokio::main]
pub async fn items_at_top() -> Result<(), ()> {
    struct Local;
    let _ = Local;
    Ok(())
}

#[tokio::main]
pub async fn elided_lifetime(x: &str) -> &str {
    x
}

pub struct Holder(i32);

impl Holder {
    #[tokio::main]
    pub async fn get(&self) -> &i32 {
        &self.0
    }

    #[tokio::main]
    pub async fn into_self(self) -> Self {
        self
    }
}

#[tokio::main]
pub async fn generic_return<T: Default>() -> T {
    T::default()
}

#[tokio::main]
pub async fn diverging_with_return_type() -> Result<(), ()> {
    loop {}
}
