use tokio::net::TcpListener;

mod auth;
mod db;
mod routes;
mod schema;
mod services;
mod state;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in the environment");

    let pool = db::connect(&database_url)
        .await
        .expect("Failed to connect to the database");

    db::run_migrations(&pool)
        .await
        .expect("Failed to run database migrations");

    let listener = TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("Unable to bind to address");

    println!("Listening on {}", listener.local_addr().unwrap());

    let app = routes::app(pool);

    axum::serve(listener, app)
        .await
        .expect("Error serving application");
}
