mod query_handler;
mod models;
mod route;
mod db;
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::CorsLayer;

// tokio::main benötigt, um asynchrone Funktionen im main auszuführen
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL is missing. Add it to the root .env file.");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("capybeans backend");
    println!("Connected to Supabase PostgreSQL.");

    sqlx::migrate!("./migrations").run(&pool).await?;
    println!("Migrationen angewendet");

    let app = route::create_routes(pool).layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Backend listening on http://127.0.0.1:3000");

    axum::serve(listener, app).await?;
    Ok(())
}