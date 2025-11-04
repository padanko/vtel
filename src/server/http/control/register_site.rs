use crate::{SETTING, utils};
use crate::models::sites::VtelSite;
use super::super::response::StatusCode;

pub(in crate::server::http) async fn endpoint(body: Option<String>) -> (Vec<u8>, StatusCode, String) {

    if let Some(body) = body {

        let parameters = utils::url_encode::UrlEncode::decode(&body);

        if let (Some(subdomain), Some(password)) = (parameters.get("subdomain"), parameters.get("password")) {
            match VtelSite::new(subdomain, password) {
                Some(site) => {
                    
                    match site.register().await {
                        Ok(()) => {
                            let result_url = format!("https://{}.{}/", subdomain, &SETTING.mainhost);
                            (include_str!("../../../../Static/register-result.html").replace("<! URL !>", &result_url).as_bytes().to_vec(), StatusCode::Ok200, String::from("text/html"))
                        },
                        Err(e) => {
                            (format!("エラー「{e}」により、サイトを作成できませんでした。").as_bytes().to_vec(), StatusCode::InternalServerError500, String::from("text/html"))
                        }
                    } 
                
                }
                None => {
                    (String::from("何らかのエラーにより、サイトを作成できませんでした。").as_bytes().to_vec(), StatusCode::InternalServerError500, String::from("text/html"))
                }
            }
        } else {
            (String::from("パラメータが足りません。").as_bytes().to_vec(), StatusCode::InternalServerError500, String::from("text/html"))
        }
    } else {
        (String::from("ボディが存在しません。").as_bytes().to_vec(), StatusCode::InternalServerError500, String::from("text/html"))
    }

}