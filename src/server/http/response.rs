// // これらの列挙型は実際に使うものだけを選んでいる
// #[derive(Clone)]
// pub(super) enum FileType {
//     Html,
//     Css
// }

// 上に同じ

#[derive(Clone)]
pub(super) enum StatusCode {
    // 2xx系
    Ok200,
    
    // 4xx系
    Forbidden403,
    NotFound404,
    MethodNotAllowed405,
    
    // 5xx系
    InternalServerError500,
    NotImplemented501,
    HttpVersionNotSupported505
}

// fn to_contenttype(filetype: FileType) -> String {
//     match filetype {
//         FileType::Html => String::from("text/html"),
//         FileType::Css => String::from("text/css")
//     }
// }

fn to_statuscode(statuscode: StatusCode) -> String {
    match statuscode {
        StatusCode::Ok200 => String::from("200 OK"),
        StatusCode::Forbidden403 => String::from("403 Forbidden"),
        StatusCode::NotFound404 => String::from("404 Not Found"),
        StatusCode::MethodNotAllowed405 => String::from("405 Method Not Allowed"),
        StatusCode::InternalServerError500 => String::from("500 Internal Server Error"),
        StatusCode::NotImplemented501 => String::from("501 Not Implemented"),
        StatusCode::HttpVersionNotSupported505 => String::from("505 Http Version Not Supported"),
    }
}

pub(super) struct Response {
    pub(super) content_type: String,
    pub(super) statuscode: StatusCode,
    pub(super) body: Vec<u8>,
}

impl Response {
    pub(super) fn to_bytes(&mut self) -> Vec<u8> {
        let mut base = format!("{} {}\nContent-Type: {}\n\n",
            super::SUPPORT_VER,
            to_statuscode(self.statuscode.clone()),
            self.content_type.clone(),
        ).as_bytes().to_vec();

        base.append(&mut self.body.to_vec());

        base
    }
}