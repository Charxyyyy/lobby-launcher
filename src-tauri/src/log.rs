#[macro_export]
macro_rules! log {
    ($level:expr, $($arg:tt)*) => {
        tracing::log!($level, $($arg)*);
    };
}

pub use tracing;
