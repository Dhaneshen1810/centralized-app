use tokio::net::TcpListener;

mod auth;
mod routes;
mod schema;
mod services;

#[tokio::main]
async fn main() {
    // Load environment variables (JWT_SECRET, etc.)
    dotenvy::dotenv().ok();

    let listener = TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Unable to bind to address");

    println!("Listening on {}", listener.local_addr().unwrap());

    // ✅ no .await here anymore
    let app = routes::app();

    axum::serve(listener, app)
        .await
        .expect("Error serving application");
}
