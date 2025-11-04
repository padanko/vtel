use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}};
use crate::SETTING;
use super::{request, response};

pub async fn accept() -> Result<(), Box<dyn std::error::Error>>{
    let server_addr = format!("{}:{}", &SETTING.address, &SETTING.port_http);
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

    let request_string = String::from_utf8_lossy(&request);

    let (html, statuscode, filetype) = if let Some(request_) = request::HttpRequest::from(&request_string.to_string()) {
        println!("HTTP [{}]\t\t\t{}{}\t\t{}", addr, &request_.host, &request_.path, chrono::Local::now().format("%Y-%m-%d.%H:%M:%S"));
        super::route::route_html(&request_.host, &request_.path, request_.method, request_.body).await
    } else {
        super::route::route_html(&SETTING.mainhost, "", request::Method::GET, None).await
    };

    let mut response_string = response::Response { content_type: filetype, statuscode: statuscode, body: html };

    match stream.write_all(&response_string.to_bytes()).await {
        Ok(()) => { },
        Err(e) => eprintln!("{e}")
    }

}