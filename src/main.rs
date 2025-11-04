use tokio;
use once_cell::sync::Lazy;

pub mod utils;
pub mod server;
pub mod models;

const SETTING: Lazy<utils::config::ApplicationConfig> = Lazy::new(|| {
    utils::config::load_conf().expect("設定ファイルがありません")
});


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{

    let _ = tokio::spawn(async {
        let _ = server::http::server::accept().await;
    }); // HTTPサーバー

    tokio::spawn(async {
        let _ = server::vfup::server::accept().await;
    }).await?; // VFUPサーバー

    Ok(())
}