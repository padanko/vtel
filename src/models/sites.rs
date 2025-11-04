use chrono::{Local, NaiveDateTime};
use sqlx::prelude::FromRow;
use sqlx::{Pool, query, query_as, Postgres};
use crate::utils::hash::sha512;
use crate::SETTING;
#[derive(FromRow)]
pub struct VtelSite {
    site_id: String,
    password: String,
    period: NaiveDateTime
}

#[derive(FromRow)]
pub struct File {
    site_id: String,
    filename: String,
    pub body: Vec<u8>
}

pub fn check_site_id_valid(site_id: &str) -> bool {
    site_id.chars().all(|c| "abcdefghijklmnopqrstuvwxyz-1234567890".contains(c))
}

impl VtelSite {
    pub fn new(site_id: &str, password: &str) -> Option<Self> {
        let period = Local::now().naive_local().checked_add_months(chrono::Months::new(1));        

        if let Some(period) = period {

            Some(Self {
                site_id: site_id.to_string(),
                password: sha512(password),
                period: period
            })
        } else {
            None
        }
    }

    pub async fn register(&self) -> Result<(), Box<dyn std::error::Error>> {
        let pool: Pool<Postgres> = Pool::connect(&format!("postgresql://{}:{}@{}:{}/{}",
            &SETTING.db_user,
            &SETTING.db_pass,
            &SETTING.db_host,
            &SETTING.db_port,
            &SETTING.db_name
        )).await?;
    
        query(include_str!("../../sql/create-site.sql"))
            .bind(&self.site_id)
            .bind(&self.password)
            .bind(&self.period)
            .execute(&pool)
            .await?;

        Ok(())
    }

    pub async fn get_file(&self, path: &str) -> Result<File, Box<dyn std::error::Error>> {
        let pool: Pool<Postgres> = Pool::connect(&format!("postgresql://{}:{}@{}:{}/{}",
            &SETTING.db_user,
            &SETTING.db_pass,
            &SETTING.db_host,
            &SETTING.db_port,
            &SETTING.db_name
        )).await?;
        
        Ok(
            query_as::<Postgres, File>(include_str!("../../sql/get-file.sql"))
                .bind(&self.site_id)
                .bind(path)
                .fetch_one(&pool)
                .await?
        )

    }

    pub async fn new_file(&self, path: &str, body: Vec<u8>) -> Result<(), Box<dyn std::error::Error>> {
        let pool: Pool<Postgres> = Pool::connect(&format!("postgresql://{}:{}@{}:{}/{}",
            &SETTING.db_user,
            &SETTING.db_pass,
            &SETTING.db_host,
            &SETTING.db_port,
            &SETTING.db_name
        )).await?;

        query_as::<Postgres, VtelSite>(include_str!("../../sql/password-check.sql"))
            .bind(&self.password)
            .bind(&self.site_id)
            .fetch_one(&pool)
            .await?;  // 結果がなかったらパスワードが間違ってるかサイトがないということでエラー
        

        query::<Postgres>(include_str!("../../sql/new-file.sql"))
            .bind(&self.site_id)
            .bind(path)
            .bind(body)
            .execute(&pool)
            .await?;
        Ok(())
    } 

    pub async fn del_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let pool: Pool<Postgres> = Pool::connect(&format!("postgresql://{}:{}@{}:{}/{}",
            &SETTING.db_user,
            &SETTING.db_pass,
            &SETTING.db_host,
            &SETTING.db_port,
            &SETTING.db_name
        )).await?;

        query_as::<Postgres, VtelSite>(include_str!("../../sql/password-check.sql"))
            .bind(&self.password)
            .bind(&self.site_id)
            .fetch_one(&pool)
            .await?;  // 結果がなかったらパスワードが間違ってるかサイトがないということでエラー
        
        query::<Postgres>(include_str!("../../sql/del-file.sql"))
            .bind(&self.site_id)
            .bind(path)
            .execute(&pool)
            .await?;
        
        Ok(())
    } 

    pub async fn del_file_startswith(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let pool: Pool<Postgres> = Pool::connect(&format!("postgresql://{}:{}@{}:{}/{}",
            &SETTING.db_user,
            &SETTING.db_pass,
            &SETTING.db_host,
            &SETTING.db_port,
            &SETTING.db_name
        )).await?;

        query_as::<Postgres, VtelSite>(include_str!("../../sql/password-check.sql"))
            .bind(&self.password)
            .bind(&self.site_id)
            .fetch_one(&pool)
            .await?;  // 結果がなかったらパスワードが間違ってるかサイトがないということでエラー
        
        query::<Postgres>(include_str!("../../sql/del-file-startswith.sql"))
            .bind(&self.site_id)
            .bind(&format!("{}%", path))
            .execute(&pool)
            .await?;
        
        Ok(())
    } 

}