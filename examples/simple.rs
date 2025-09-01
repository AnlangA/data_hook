//! Simple example showing basic usage of data_hook
//!
//! This example shows how to create a simple collector and use the data_hook! macro.

use data_hook::{data_hook, set_collector, Collect, Record};

/// A simple collector that prints data to stdout
struct PrintCollector;

impl Collect for PrintCollector {
    fn collect(&self, record: &Record) {
        println!("[{}] {}", record.category, record.data);
    }
}

fn main() {
    println!("Simple Data Hook Example");
    println!("========================");
    
    // Set up the print collector
    static COLLECTOR: PrintCollector = PrintCollector;
    set_collector(&COLLECTOR);
    
    // Use the data_hook! macro
    data_hook!("info", "Application started");
    data_hook!("user_action", "User {} performed action: {}", "alice", "login");
    data_hook!("performance", "Operation took {} ms", 42);
    
    // From different modules
    other_module::do_something();
    
    data_hook!("info", "Application finished");
}

mod other_module {
    use data_hook::data_hook;
    
    pub fn do_something() {
        data_hook!("debug", "Doing something in other module");
        data_hook!("performance", "Function execution time: {} μs", 150);
    }
}
