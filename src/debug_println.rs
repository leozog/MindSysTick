macro_rules! println {
    ($($arg:tt)*) => {
        if cfg!(debug_assertions) {
            std::println!($($arg)*);
        }
    };
}

macro_rules! eprintln {
    ($($arg:tt)*) => {
        if cfg!(debug_assertions) {
            std::eprintln!($($arg)*);
        }
    };
}
