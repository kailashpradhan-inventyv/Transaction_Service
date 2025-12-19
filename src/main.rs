use std::{thread, time::Duration};

use tokio::net::TcpListener;

use crate::{configuration::initialize_config, routes::get_routes, utils::logger::startLogger};

pub mod configuration;
pub mod healthcheck;
pub mod routes;
pub mod utils;
#[tokio::main]
async fn main() {
    startLogger();
    match initialize_config().await {
        Ok(_) => {
            log::info!("Configuration initialized successfully.");

            // To store handles of any additional threads you may spawn
            let mut handles: Vec<std::thread::JoinHandle<()>> = vec![];

            // dotenv::dotenv().ok();
            thread::sleep(Duration::from_secs(30));
            // Spawn the Axum HTTP server in a separate thread
            let server_handler =
                add_to_thread(start_axum_server, "Transaction Service API".into(), 0);
            handles.push(server_handler);

            // Block until all threads complete execution
            for handle in handles {
                handle.join().unwrap();
            }
        }
        Err(e) => {
            log::error!("Failed to initialize configuration: {}", e);
        }
    }
    println!("Hello, world!");
}

/// Spawns a new thread that continuously runs the given function with an sleep interval.
///
/// # Arguments
/// - `functions`: The function to execute in a loop.
/// - `service_name`: A name for the thread, useful for debugging/logging.
/// - `sleep_time`: Number of seconds to sleep between function executions.
///
/// # Returns
/// A `JoinHandle<()>` to track or join the thread later.
///
/// # Example
/// ```
/// let handler = add_to_thread(my_service_function, "MyService".to_string(), 10);
/// ```
pub fn add_to_thread<F>(
    functions: F,
    service_name: String,
    sleep_time: u64,
) -> std::thread::JoinHandle<()>
where
    F: Fn() + std::marker::Send + std::marker::Copy + 'static,
{
    // Create a named thread for the service
    let common_handler = std::thread::Builder::new()
        .name(service_name.clone())
        .spawn(move || {
            loop {
                functions();
                std::thread::sleep(std::time::Duration::from_secs(sleep_time));
            }
        });
    log::info!("{:?} Service Started", service_name);
    common_handler.unwrap()
}

/// Asynchronously starts the Axum web server on the configured port.
///
/// This function:
/// - Reads the port from configuration.
/// - Binds a `TcpListener` to that port.
/// - Starts serving the Axum app built by `get_routes()`.
#[tokio::main]
async fn start_axum_server() {
    let app = get_routes();
    let port = configuration::get::<String>("port");
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .unwrap();
    println!("Server started on port: {}", port);
    // Start the Axum server
    axum::serve(listener, app)
        .await
        .expect("Something went wrong!");
}
