use axum::routing::post;
use axum::{Router, extract::State, routing::get};
use postgres::Client;
use rust_echo_server::User;
use sqlx::PgPool;
use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read},
    sync::{Arc, RwLock},
};

mod db_utils;

// fn append_user(users_map_arc: Arc<RwLock<HashMap<String, User>>>, user: User) -> io::Result<usize> {
//     fs::create_dir_all("src/data").unwrap();
//
//     let mut file = OpenOptions::new()
//         .append(true)
//         .create(true)
//         .open("src/data/usuario.json")
//         .unwrap();
//
//     let user_json = serde_json::to_string(&user).unwrap();
//     writeln!(file, "{}", user_json)?;
//     let mut users_map = users_map_arc.write().unwrap();
//     users_map.insert(user.username.clone(), user);
//     let map_size = users_map.len();
//     Ok(map_size)
// }

// fn handle_client(
//     users_map: Arc<RwLock<HashMap<String, User>>>,
//     mut client_socket: TcpStream,
// ) -> io::Result<()> {
//     let mut buffer = [0; 4096];
//     loop {
//         let bytes_lidos = client_socket.read(&mut buffer)?;
//         if bytes_lidos == 0 {
//             println!("Cliente desconectou.");
//             break;
//         }
//         let bytes_received = &buffer[..bytes_lidos];
//         let user: User = serde_json::from_slice(bytes_received)?;
//         let mapa_para_append = Arc::clone(&users_map);
//         let _ = append_user(mapa_para_append, user);
//     }
//     Ok(())
// }

fn refill_map(users_map_arc: Arc<RwLock<HashMap<String, User>>>) -> Result<(), Box<dyn Error>> {
    let file = File::open("src/data/usuario.json")?;
    let reader = BufReader::new(file);

    // let mut transaction = db.transaction()?;
    for line in reader.lines() {
        let line = line?;
        let clean_line = line.trim();
        let user: User = serde_json::from_str(clean_line)?;

        // transaction.execute(
        //     "INSERT INTO users (username, hashed_password) VALUES ($1, $2) ON CONFLICT (username) DO NOTHING",
        //     &[&user.nome, &password_str],
        // )?;
        //
        print!("refiled");
        users_map_arc
            .write()
            .unwrap()
            .insert(user.username.clone(), user);
    }
    // transaction.commit()?;

    Ok(())
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let users_map = Arc::new(RwLock::new(HashMap::new()));
    let users_map_arc = Arc::clone(&users_map);
    let pool = db_utils::connect_db().await?;
    refill_map(users_map_arc)?;

    // let listener = TcpListener::bind("127.0.0.1:3000")?;
    // for client_socket in listener.incoming() {
    //     let client_socket = client_socket?;
    //     let users_map_arc = Arc::clone(&users_map);
    //     let _handle_users_thread =
    //         thread::spawn(move || handle_client(users_map_arc, client_socket));
    // }
    //

    let app = Router::new()
        .route("/users", get(db_utils::get_users))
        .route("/users", post(db_utils::create_user))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();

    let users_map_arc = Arc::clone(&users_map);
    let users_map_to_read = users_map_arc.read().unwrap();

    for (nome, user) in users_map_to_read.iter() {
        println!("Usuário cadastrado: {} com a senha de {user:?} bytes", nome);
    }
    Ok(())
}
