use super::request::Method;
use super::response::StatusCode;
use crate::{SETTING, models, utils};

use super::control;

pub(super) async fn route_html(host: &str, path: &str, method: Method, body: Option<String>) -> (Vec<u8>, StatusCode, String) {


    if host == &SETTING.mainhost {
        match method {
            Method::GET => {
                match path {
                    "/" => (include_bytes!("../../../Static/index.html").to_vec(), StatusCode::Ok200, String::from("text/html")),
                    "/register/" => (include_bytes!("../../../Static/register.html").to_vec(), StatusCode::Ok200, String::from("text/html")),
                    "/style.css" => (include_bytes!("../../../Static/style.css").to_vec(), StatusCode::Ok200, String::from("text/css")),
                    _ => {
                        (String::from("Not Found").as_bytes().to_vec(), StatusCode::NotFound404, String::from("text/html"))
                    }
                }
            },
            Method::POST => {
                match path {
                    "/register/" => control::register_site::endpoint(body).await,
                    _ => {
                        (String::from("Not Found").as_bytes().to_vec(), StatusCode::NotFound404, String::from("text/html"))
                    }
                }
            }
        }
    } else {
        let subdomain = host.replace(&format!(".{}", &SETTING.mainhost), "");
        let (path, _) = path.split_once('?').unwrap_or((path, ""));
        if let (Some(site), Ok(to_mimetype)) = (models::sites::VtelSite::new(&subdomain, ""), utils::mimetype::ToMimetype::new().await) {

            let path = if path.ends_with("/") {
                format!("{}index.html", path)
            } else {
                path.to_string()
            };

            match site.get_file(&path).await {
                Ok(file) => {
                    (file.body, StatusCode::Ok200, to_mimetype.path_to_mimetype(&path).unwrap_or(&String::from("text/plain")).to_string())
                },
                Err(_) => {
                    (format!("Not Found(2)").as_bytes().to_vec(), StatusCode::NotFound404, String::from("text/html"))
                }
            }
        } else {
            (String::from("Not Found").as_bytes().to_vec(), StatusCode::NotFound404, String::from("text/html"))
        }
    }
}