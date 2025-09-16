use super::setting::Setting; //ไฟล์ อยู่ Dir เดียวกันสามารถใช้ Super ได้ ถ้าข้าม Dir ใช้ crate
use sqlx::{postgres::PgPoolOptions, Pool, Postgres};
use std::sync::Arc;

//ใช้ async await เพราะว่าการต่อ Database ต้องรอ
pub async fn conn_getting(setting: Arc<Setting>) -> Result<Pool<Postgres>, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&setting.database.url_getting())
        .await?;

    Ok(pool)
}