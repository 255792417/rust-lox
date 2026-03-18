#[macro_export]
macro_rules! error {
    ($line:expr) => {
        $crate::error::error($line, "")
    };
    ($line:expr, $($arg:tt)*) => {
        $crate::error::error($line, &format!($($arg)*))
    };
}

pub fn error(line: usize, message: &str) {
    report(line, "", message);
}

pub fn report(line: usize, location: &str, message: &str) {
    eprintln!("[line {}] Error{}: {}", line, location, message);
}
