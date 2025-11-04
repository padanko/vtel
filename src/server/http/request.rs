use std::collections::HashMap;

pub(super) enum Method {
    GET,
    POST
}

pub(super) struct HttpRequest {
    pub(super) path: String,
    pub(super) host: String,
    pub(super) method: Method,
    pub(super) body: Option<String>
}


impl HttpRequest {
    pub(super) fn from(request: &str) -> Option<Self> {
        let lines = &request.lines()
            .map(|line| line.to_string())
            .collect::<Vec<String>>(); 

        let (method, path) = if let Some(firstline) = lines.get(0) {
            let column = firstline.split(" ")
                .map(|col| col.to_string())
                .collect::<Vec<String>>();
            
            match (column.get(0), column.get(1), column.get(2)) {
                (Some(method), Some(path), Some(http_ver)) => {
                    if http_ver == super::SUPPORT_VER {
                        (if method == "POST" {
                            Method::POST
                        } else {
                            Method::GET
                        }, path.to_string())
                    } else {
                        return None;
                    }
                },
                _ => { return None; }
            }
        
        } else {
            return None;
        };
        let (headers, body) = header_parse(&request);

        if let Some(host) = headers.get("Host") {
            Some(Self { path: path, host: host.to_string(), method: method, body: body})
        } else {
            None
        }
        
    }
}

fn header_parse(request: &str) -> (HashMap<String, String>, Option<String>) {
    let mut headers = HashMap::new();
    let mut body = false;
    let mut body_ = None;

    for header in request.lines().skip(1) {
        if !header.is_empty() && !body {
            let key_and_val = header.splitn(2, ": ")
                .map(|col| col.to_string())
                .collect::<Vec<String>>();

            if let (Some(key), Some(val)) = (key_and_val.get(0), key_and_val.get(1)) {
                headers.insert(key.to_string(), val.to_string());
            }
        } else if !header.is_empty() && body {
            body_ = Some(header.to_string())
        }


        if header.is_empty() {
            body = true;
        }
        
    }

    (headers, body_)
}