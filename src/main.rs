
use bincode::{Decode, Encode, config};
use tokio::io::AsyncWriteExt;
use tokio::{
    fs,
    io::{AsyncBufReadExt, BufReader},
    net::TcpStream,
};

#[derive(Encode, Decode, Debug)]
enum MessageType {
    Execution,
    Stdin,
}

#[derive(Encode, Decode, Debug)]
struct Message {
    message_type: MessageType,
    language: String,
    code: String,
}

#[tokio::main]
async fn main() {

    let mut stream = TcpStream::connect("127.0.0.1:8000")
        .await
        .expect("Failed to establish connection to port 8000");

    let code = fs::read_to_string("temp/main.rs")
        .await
        .expect("Failed to read file");

    let message = Message {
        message_type: MessageType::Execution,
        language: "rust".to_string(),
        code,
    };

    let request_data =
        bincode::encode_to_vec(message, config::standard()).expect("Failed to encode into binary");
    let request_length = request_data.len() as u32;
    println!("Sending binary payload of size: {}", request_length);

    stream
        .write_all(&request_length.to_ne_bytes())
        .await
        .unwrap();

    stream
        .write_all(&request_data)
        .await
        .expect("Failed to write buffer into stream");
    stream.flush().await.unwrap();

    let mut reader = BufReader::new(stream).lines();

    while let Some(line) = reader.next_line().await.unwrap() {
        println!("{line}");
    }
}
