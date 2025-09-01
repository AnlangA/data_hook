//! # Data Hook
//!
//! A lightweight data collection facade similar to the `log` crate.
//!
//! The `data_hook` crate provides a simple API for collecting data that abstracts
//! over the actual data processing implementation. Libraries can use the data collection
//! API provided by this crate, and the consumer can choose the collector implementation
//! that is most suitable for their use case.
//!
//! If no collector implementation is selected, the facade falls back to a "noop"
//! implementation that ignores all data collection requests. The overhead in this case
//! is very small - just an integer load, comparison and jump.
//!
//! # Usage
//!
//! The basic use of the data_hook crate is through the `data_hook!` macro:
//!
//! ```
//! use data_hook::data_hook;
//!
//! data_hook!("user_action", "User clicked button: {}", "submit");
//! data_hook!("performance", "Request took {} ms", 150);
//! ```
//!
//! # Collectors
//!
//! Data hook supports pluggable collectors through the `Collect` trait.
//! The consumer of libraries using data_hook should provide a collector implementation.

use std::sync::OnceLock;

/// A data record containing collected information
#[derive(Debug, Clone)]
pub struct Record {
    /// Category or type of the data
    pub category: String,
    /// The actual data content
    pub data: String,
}

impl Record {
    /// Create a new data record
    pub fn new(category: String, data: String) -> Self {
        Self {
            category,
            data,
        }
    }
}

/// Trait for data collectors
pub trait Collect: Send + Sync {
    /// Process a collected data record
    fn collect(&self, record: &Record);

    /// Flush any buffered data (optional)
    fn flush(&self) {}
}

/// A no-op collector that discards all data
struct NoOpCollector;

impl Collect for NoOpCollector {
    fn collect(&self, _record: &Record) {
        // Do nothing
    }
}

/// Global collector instance
static COLLECTOR: OnceLock<&'static dyn Collect> = OnceLock::new();

/// Set the global data collector
///
/// This function should be called once at the start of the program to set up
/// the data collection backend.
pub fn set_collector(collector: &'static dyn Collect) {
    let _ = COLLECTOR.set(collector);
}

/// Get the global collector, returning a no-op collector if none is set
fn collector() -> &'static dyn Collect {
    static NO_OP: NoOpCollector = NoOpCollector;
    match COLLECTOR.get() {
        Some(collector) => *collector,
        None => &NO_OP,
    }
}

/// Collect data using the global collector
pub fn collect(record: Record) {
    collector().collect(&record);
}

/// The main data collection macro
///
/// # Examples
///
/// Basic usage:
/// ```
/// use data_hook::data_hook;
/// 
/// data_hook!("user_action", "Button clicked");
/// ```
///
/// With formatting:
/// ```
/// use data_hook::data_hook;
/// 
/// let user_id = 123;
/// data_hook!("user_action", "User {} logged in", user_id);
/// ```
#[macro_export]
macro_rules! data_hook {
    ($category:expr, $($arg:tt)+) => {
        $crate::collect($crate::Record::new(
            $category.to_string(),
            format!($($arg)+)
        ))
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct TestCollector {
        records: Arc<Mutex<Vec<Record>>>,
    }

    impl TestCollector {
        fn new() -> (Self, Arc<Mutex<Vec<Record>>>) {
            let records = Arc::new(Mutex::new(Vec::new()));
            (Self { records: records.clone() }, records)
        }
    }

    impl Collect for TestCollector {
        fn collect(&self, record: &Record) {
            if let Ok(mut records) = self.records.lock() {
                records.push(record.clone());
            }
        }
    }

    #[test]
    fn test_data_hook_macro() {
        let (collector, records) = TestCollector::new();
        let collector: &'static TestCollector = Box::leak(Box::new(collector));
        set_collector(collector);

        data_hook!("test", "Hello, world!");
        data_hook!("test", "Number: {}", 42);

        let records = records.lock().unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].category, "test");
        assert_eq!(records[0].data, "Hello, world!");
        assert_eq!(records[1].data, "Number: 42");
    }

    #[test]
    fn test_record_creation() {
        let record = Record::new("test_category".to_string(), "test data".to_string());
        assert_eq!(record.category, "test_category");
        assert_eq!(record.data, "test data");
    }
}
