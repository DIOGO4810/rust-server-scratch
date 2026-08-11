use postgres::Client;
use rust_echo_server::User;
use std::error::Error;
use std::io::{self, Write};
use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read},
    net::{TcpListener, TcpStream},
    sync::{Arc, RwLock},
    thread,
};

mod db_utils;

fn append_user(users_map_arc: Arc<RwLock<HashMap<String, User>>>, user: User) -> io::Result<usize> {
    fs::create_dir_all("src/data").unwrap();

    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("src/data/usuario.json")
        .unwrap();

    let user_json = serde_json::to_string(&user).unwrap();
    writeln!(file, "{}", user_json)?;
    let mut users_map = users_map_arc.write().unwrap();
    users_map.insert(user.nome.clone(), user);
    let map_size = users_map.len();
    Ok(map_size)
}

fn handle_client(
    users_map: Arc<RwLock<HashMap<String, User>>>,
    mut client_socket: TcpStream,
) -> io::Result<()> {
    let mut buffer = [0; 4096];
    loop {
        let bytes_lidos = client_socket.read(&mut buffer)?;
        if bytes_lidos == 0 {
            println!("Cliente desconectou.");
            break;
        }
        let bytes_received = &buffer[..bytes_lidos];
        let user: User = serde_json::from_slice(bytes_received)?;
        let mapa_para_append = Arc::clone(&users_map);
        let _ = append_user(mapa_para_append, user);
    }
    Ok(())
}

fn refill_map(
    users_map_arc: Arc<RwLock<HashMap<String, User>>>,
    mut db: Client,
) -> Result<(), Box<dyn Error>> {
    let file = File::open("src/data/usuario.json")?;
    let reader = BufReader::new(file);

    let mut transaction = db.transaction()?;
    for line in reader.lines() {
        let line = line?;
        let clean_line = line.trim();
        let user: User = serde_json::from_str(clean_line)?;
        let password_str = hex::encode(&user.password);

        transaction.execute(
            "INSERT INTO users (username, hashed_password) VALUES ($1, $2) ON CONFLICT (username) DO NOTHING",
            &[&user.nome, &password_str],
        )?;

        users_map_arc
            .write()
            .unwrap()
            .insert(user.nome.clone(), user);
    }
    transaction.commit()?;

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let users_map = Arc::new(RwLock::new(HashMap::new()));
    let users_map_arc = Arc::clone(&users_map);
    let db = db_utils::connect_db()?;
    refill_map(users_map_arc, db)?;
    let listener = TcpListener::bind("127.0.0.1:3000")?;
    for client_socket in listener.incoming() {
        let client_socket = client_socket?;
        let users_map_arc = Arc::clone(&users_map);
        let _handle_users_thread =
            thread::spawn(move || handle_client(users_map_arc, client_socket));
    }

    let users_map_arc = Arc::clone(&users_map);
    let users_map_to_read = users_map_arc.read().unwrap();

    for (nome, user) in users_map_to_read.iter() {
        println!("Usuário cadastrado: {} com a senha de {user:?} bytes", nome);
    }
    Ok(())
}
