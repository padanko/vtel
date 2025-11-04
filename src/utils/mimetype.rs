use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

const EXT_TO_MIMETYPE_TABLE_FILEPATH: &str = "./ext-mimetype-table.txt";

pub struct ToMimetype {
    table: HashMap<String, String>
}

impl ToMimetype {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error + Send + 'static>>{

        let mut table = HashMap::new();
        let file = File::open(EXT_TO_MIMETYPE_TABLE_FILEPATH);

        match file {
            Ok(file) => {

                for line in BufReader::new(file).lines() {
                    if let Ok(line) = line {
                        if line.is_empty() || line.starts_with("#") {
                            // コメントか空行
                        } else {
                            let splitted_line = line.splitn(2, "->")
                                .map(|column| column.to_string())
                                .collect::<Vec<String>>();
                            
                            if let (Some(ext), Some(mimetype)) = (splitted_line.get(0), splitted_line.get(1)) {
                                table.insert(ext.clone(), mimetype.clone());
                            }
                        }
                    }
                }

            },
            Err(_) => { }
        }
        
        Ok(Self {
            table: table
        })
    }

    pub fn ext_to_mimetype(&self, ext: &str) -> Option<&String> {
        self.table.get(ext)
    }

    pub fn path_to_mimetype(&self, path: &str) -> Option<&String> {

        let parts = path.rsplitn(2, ".")
            .map(|part| part.to_string())
            .collect::<Vec<String>>();

        if let Some(ext) = parts.get(0) {
            self.table.get(ext)
        } else {
            None
        }
    }
}

// #[cfg(test)]
// mod test {
//     use super::*;

//     #[test]
//     fn ext_check() {
//         let mimetype_converter = ToMimetype::new().unwrap();
//         let ext = mimetype_converter.ext_to_mimetype("png");
//         assert_eq!(ext, Some(&String::from("image/png")));
//     }

//     #[test]
//     fn path_check() {
//         let mimetype_converter = ToMimetype::new().unwrap();
//         let ext = mimetype_converter.path_to_mimetype("Hello.world.jpg");
//         assert_eq!(ext, Some(&String::from("image/jpeg")));
//         let ext = mimetype_converter.path_to_mimetype("Birds/Parrot.jpeg");
//         assert_eq!(ext, Some(&String::from("image/jpeg")));
//     }

    
// }