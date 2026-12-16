mod authorization;
mod db;
mod rewards;
mod route;

use authorization::AuthConfig;
use axum::http::{HeaderValue, Method, header};
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::{Any, CorsLayer};

// tokio::main benötigt, um asynchrone Funktionen im main auszuführen
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL is missing. Add it to the root .env file.");
    let supabase_url = std::env::var("SUPABASE_URL")
        .expect("SUPABASE_URL is missing. Add it to the root .env file.");
    let supabase_anon_key = std::env::var("SUPABASE_ANON_KEY")
        .expect("SUPABASE_ANON_KEY is missing. Add it to the root .env file.");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    println!("capybeans backend");
    println!("Connected to Supabase PostgreSQL.");

    sqlx::migrate!("./migrations").run(&pool).await?;
    println!("Migrationen angewendet");

    let auth = AuthConfig {
        supabase_url,
        supabase_anon_key,
        http: reqwest::Client::new(),
    };

    // Authorization header must be allowed for browser requests.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT]);

    let app = route::create_routes(pool, auth).layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("Backend listening on http://127.0.0.1:3000");

    axum::serve(listener, app).await?;
    Ok(())
}
