use std::process::Stdio;

use bincode::{Decode, Encode, config};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::{
    fs,
    io::{AsyncBufReadExt, BufReader},
    net::TcpStream,
};
use uuid::Uuid;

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
    let id = Uuid::new_v4();
    let name = format!("executor-{}", id);
    let cidfile = format!("temp/{}.cid", id);

    let mut child = Command::new("docker")
        .args([
            "run",
            "--name",
            &name,
            "--cidfile",
            &cidfile,
            "--read-only",
            "--rm",
            "-p",
            "8000:8000",
            "--tmpfs",
            "/tmp:rw,nosuid,nodev,noexec,size=128m",
            "--memory",
            "256m",
            "--pids-limit",
            "64",
            "--cpus",
            "0.5",
            "--cap-drop",
            "ALL",
            "--security-opt",
            "no-new-privileges",
            "executor-rust",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn child");

    let stdout = child.stdout.take().expect("No stdout");
    let mut reader = BufReader::new(stdout);

    let mut first_line = String::new();
    reader
        .read_line(&mut first_line)
        .await
        .expect("Failed to read log");

    let mut stream = TcpStream::connect("127.0.0.1:8000")
        .await
        .expect("Failed to establish connection to port 8000");

    let code = fs::read_to_string("temp/main.rs")
        .await
        .expect("Failed to read file");

    let message = Message {
        message_type: MessageType::Execution,
        language: "javascript".to_string(),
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

    let mut stop_child = Command::new("docker")
        .args(["stop", &name])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to stop container");

    let stdout = stop_child.stdout.take().expect("No stdout");
    let mut reader = BufReader::new(stdout);

    let mut first_line = String::new();
    reader
        .read_line(&mut first_line)
        .await
        .expect("Failed to read log");

    fs::remove_file(cidfile).await.expect("Failed to remove cid file");
}
