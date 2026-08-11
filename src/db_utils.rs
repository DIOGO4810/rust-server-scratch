use std::env;

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use postgres::{Client, Error, NoTls};
use rust_echo_server::User;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

#[derive(Serialize, Deserialize, FromRow)]
pub struct UserResponse {
    pub id: i32,
    pub username: String,
}

pub async fn connect_db() -> Result<PgPool, sqlx::Error> {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env file");
    // Conecta de forma assíncrona usando o SQLx
    let pool = PgPool::connect(&database_url).await?;

    // Executa a criação da tabela usando SQLx
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id SERIAL PRIMARY KEY,
            username VARCHAR(50) NOT NULL UNIQUE,
            hashed_password VARCHAR(255) NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        );",
    )
    .execute(&pool)
    .await?;

    println!("Connected safely with SQLx!");
    Ok(pool)
}

pub async fn get_users(State(pool): State<PgPool>) -> Result<Json<Vec<UserResponse>>, String> {
    let users = sqlx::query_as::<_, UserResponse>("SELECT id,username FROM users")
        .fetch_all(&pool)
        .await
        .map_err(|err| err.to_string())?;

    Ok(Json(users))
}

pub async fn create_user(
    State(pool): State<PgPool>,
    Json(payload): Json<User>,
) -> Result<StatusCode, String> {
    sqlx::query("INSERT INTO users (username, hashed_password) VALUES ($1, $2)")
        .bind(&payload.username)
        .bind(&payload.hashed_password)
        .execute(&pool)
        .await
        .map_err(|err| err.to_string())?;

    Ok(StatusCode::CREATED)
}
