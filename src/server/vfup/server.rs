use tokio::{io::AsyncReadExt, net::{TcpListener, TcpStream}};
use chrono;
use crate::{SETTING, models::{self, sites}};

enum CtrlType {
    Insert,
    Delete,
    DeleteStartswith
}

pub async fn accept() -> Result<(), Box<dyn std::error::Error>>{
    let server_addr = format!("{}:{}", &SETTING.address, &SETTING.port_vfup);
    let bind = TcpListener::bind(&server_addr).await?;

    loop {
        let (mut stream, addr) = bind.accept().await?;
        let e = tokio::spawn(async move {
            client_handler(&mut stream, addr.to_string()).await;
        }).await;

        if let Err(e) = e {
            eprintln!("{e}");
        }
    }

    // Ok(())
}

pub async fn client_handler(stream: &mut TcpStream, addr: String) {
    let mut request: Vec<u8> = Vec::new();

    loop { // ストリームからHTTPリクエスト読み込む

        let mut buffer: [u8;1024] = [0;1024];

        match stream.read(&mut buffer).await {
            Ok(n) => {
                if let Some(buffer_) = buffer.get(0..n) {
                    for byte in buffer_ {
                        request.push(*byte);
                    }
                } else {
                    break
                }
                
                if n < 1024 { break }
            }
            Err(e) => {
                eprintln!("{e}");
            } 
        }
    }


    let mut filename = Vec::new();
    let mut filename_mode = false;
    let mut insert_mode = false;
    let mut buffer = Vec::new();

    let mut flagged = false;
    let mut flag: Option<CtrlType> = None;

    for byte in request {
        if !flagged {
            match byte {
                2 => { flag = Some(CtrlType::Insert) },
                3 => { flag = Some(CtrlType::Delete) },
                4 => { flag = Some(CtrlType::DeleteStartswith) },
                _ => { }
            }

            flagged = true;
        }
        if byte == 0 {
            filename_mode = !filename_mode
        } else if byte == 1 {
            insert_mode = true;
        } else if filename_mode {
            filename.push(byte);
        } else if insert_mode {
            buffer.push(byte);
        }
    }


    let siteid_password_and_filename = String::from_utf8_lossy(&filename);
    let siteid_password_and_filename = siteid_password_and_filename.to_string();
    let siteid_password_and_filename = siteid_password_and_filename.splitn(3, ":");

    let siteid_password_and_filename_ = siteid_password_and_filename.map(|column| column.to_string()).collect::<Vec<String>>();

    if let (Some(site_id), Some(password), Some(filename)) = (
        siteid_password_and_filename_.get(0), 
        siteid_password_and_filename_.get(1),
        siteid_password_and_filename_.get(2)
    ) {
        if let Some(site) = models::sites::VtelSite::new(site_id, password) {
            match flag {
                Some(CtrlType::Insert) => {
                    println!("VFUP [{}]\t\t\tINS\t\t{}", addr, chrono::Local::now().format("%Y-%m-%d.%H:%M:%S"));
                    let _ = site.new_file(filename, buffer).await;
                },
                Some(CtrlType::Delete) => {
                    println!("VFUP [{}]\t\t\tDEL\t\t{}", addr, chrono::Local::now().format("%Y-%m-%d.%H:%M:%S"));
                    let _ = site.del_file(filename).await;
                },
                Some(CtrlType::DeleteStartswith) => {
                    println!("VFUP [{}]\t\t\tDSW\t\t{}", addr, chrono::Local::now().format("%Y-%m-%d.%H:%M:%S"));
                    let _ = site.del_file_startswith(filename).await;
                },
                _ => { }
            }
        }
    }

}