use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Serialize, Deserialize, Debug, FromRow)]
pub struct User {
    #[serde(alias = "nome")]
    pub username: String,
    #[serde(alias = "password")]
    pub hashed_password: String,
}
