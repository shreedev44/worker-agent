use bincode::{Decode, Encode, config};
use tokio::io::{AsyncReadExt, AsyncWriteExt, ReadHalf, WriteHalf};
use tokio::{fs, net::TcpStream};

#[derive(Encode, Decode, Debug)]
struct ExecRequest {
    code: Vec<u8>,
    // args: Vec<String>,
    // env: Vec<(String, String)>,
    timeout_ms: u64,
}

enum FrameType {
    ExecRequest = 1,
    Stdin = 2,
    Stdout = 3,
    Stderr = 4,
    Exit = 5,
    Error = 6,
}

impl FrameType {
    fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::ExecRequest),
            2 => Some(Self::Stdin),
            3 => Some(Self::Stdout),
            4 => Some(Self::Stderr),
            5 => Some(Self::Exit),
            6 => Some(Self::Error),
            _ => None,
        }
    }
}

#[tokio::main]
async fn main() {
    let stream = TcpStream::connect("127.0.0.1:8000")
        .await
        .expect("Failed to establish connection to port 8000");

    let code = fs::read_to_string("temp/program.py")
        .await
        .expect("Failed to read file");

    let message = ExecRequest {
        code: code.into(),
        timeout_ms: 10000,
    };

    let (mut reader, mut writer) = tokio::io::split(stream);

    let request_data =
        bincode::encode_to_vec(message, config::standard()).expect("Failed to encode into binary");
    let request_length = request_data.len() as u32;
    println!("Sending binary payload of size: {}", request_length);

    send_frame(&mut writer, FrameType::ExecRequest, &request_data)
        .await
        .expect("Failed to send request data");

    let stdin_handle = tokio::spawn(async move {
        let mut stdin = tokio::io::stdin();
        let mut buf = [0u8; 1024];

        loop {
            let n = stdin.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            send_frame(&mut writer, FrameType::Stdin, &buf[..n]).await?;
        }

        Ok::<_, std::io::Error>(())
    });

    loop {
        match read_frame(&mut reader).await {
            Ok(Some((header, payload))) => {
                let typ = FrameType::from_u8(header).unwrap();
                let payload = String::from_utf8_lossy(&payload);
                match typ {
                    FrameType::Stdout => eprint!("{payload}"),
                    FrameType::Stderr => eprint!("{payload}"),
                    FrameType::Error => eprint!("{payload}"),
                    _ => {
                        let _ = stdin_handle.await;
                        break;
                    },
                }
            }
            Ok(None) => {
                let _ = stdin_handle.await;
                break;
            },
            Err(e) => eprintln!("Error: {e:?}"),
        }
    }

}

async fn send_frame(
    stream: &mut WriteHalf<TcpStream>,
    typ: FrameType,
    payload: &[u8],
) -> std::io::Result<()> {
    stream.write_all(&[typ as u8]).await?;
    stream
        .write_all(&(payload.len() as u32).to_be_bytes())
        .await?;
    stream.write_all(payload).await?;
    stream.flush().await?;

    Ok(())
}

async fn read_frame(stream: &mut ReadHalf<TcpStream>) -> std::io::Result<Option<(u8, Vec<u8>)>> {
    let mut header = [0u8; 5];

    if let Err(e) = stream.read_exact(&mut header).await {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            return Ok(None);
        }
        return Err(e);
    }

    let len = u32::from_be_bytes(header[1..5].try_into().unwrap());
    let mut payload = vec![0; len as usize];
    stream.read_exact(&mut payload).await?;

    Ok(Some((header[0], payload)))
}
