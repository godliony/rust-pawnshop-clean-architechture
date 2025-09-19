use std::sync::Arc;
use async_trait::async_trait;
use mockall::automock;
//Database → Repository → Entity → Use Case → Model → Handler
use crate::entities::customer::Customer;

#[async_trait]
#[automock]
pub trait CustomerRepository{
    async fn find_by_id(&self, id:i32) -> Result<Customer, sqlx::Error>;
    async fn find_by_identification_number(&self, identification_number: String) -> Result<Customer, sqlx::Error>;
    async fn find_all(&self) -> Result<Vec<Customer>, sqlx::Error>;
    async fn insert(&self, customer: Customer) -> Result<i32, sqlx::Error>;
    async fn update(&self, customer: Customer) -> Result<Customer, sqlx::Error>;
    async fn delete(&self, id: i32) -> Result<(), sqlx::Error>;
}
//ทำเพื่อให้ customer_impl ส่งไปให้ Entity
pub type SharedCustomerRepository = Arc<dyn CustomerRepository + Send + Sync>;