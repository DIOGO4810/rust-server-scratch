use std::{
    io::{self, Write},
    net::TcpStream,
};

use rust_echo_server::User;
use sha2::{Digest, Sha256};

fn hash_string(to_hash: &str) -> String {
    let mut hasher = Sha256::new();
    let password_limpa = to_hash
        .trim()
        .trim_matches(|c: char| c == '\r' || c == '\n');
    hasher.update(password_limpa.as_bytes());
    hex::encode(hasher.finalize())
}

fn send_credentials() -> io::Result<()> {
    let mut name = String::new();
    io::stdin().read_line(&mut name).unwrap();
    let mut password = String::new();
    io::stdin().read_line(&mut password).unwrap();
    let user = User {
        username: name.trim().to_owned(),
        hashed_password: hash_string(password.trim()),
    };
    println!("{user:?}");
    let mut server_socket = TcpStream::connect("127.0.0.1:3000")?;
    let buf = serde_json::to_string(&user)?;
    server_socket.write_all(buf.as_bytes())?;
    Ok(())
}

fn main() -> Result<(), String> {
    println!("1- Register \n2- Login\n4- Sair");
    loop {
        let mut option = String::new();
        io::stdin().read_line(&mut option).unwrap();
        let option_int = option.trim().parse().unwrap();
        match option_int {
            1 => send_credentials().map_err(|e| e.to_string())?,
            2 => send_credentials().map_err(|e| e.to_string())?,
            4 => break,
            _ => return Err(String::from("ERRO: Opção inválida!")),
        }
    }

    Ok(())
}
