use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct User {
    pub nome: String,
    pub password: Vec<u8>,
}
