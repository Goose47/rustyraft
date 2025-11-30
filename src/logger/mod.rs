use std::sync::{OnceLock};
use log::{Level, LevelFilter, Metadata, Record};

pub struct Logger {
    pub prefix: String,
}

impl log::Log for Logger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            println!("{:?} > {} - {}", self.prefix, record.level(), record.args());
        }
    }

    fn flush(&self) {}
}

static LOGGER: OnceLock<Logger> = OnceLock::new();

impl Logger {
    pub fn setup(prefix: String) {
        let logger = Logger { prefix };
        let _ = LOGGER.set(logger);

        log::set_logger(LOGGER.get().unwrap()).unwrap();
        log::set_max_level(LevelFilter::Info);
    }
}
