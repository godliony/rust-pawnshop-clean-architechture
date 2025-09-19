use async_trait::async_trait;
use sqlx::PgPool;
use std::sync::Arc;
use tracing::error;
//Database → Repository → Entity → Use Case → Model → Handler
use crate::entities::customer::Customer;

use super::customer::{CustomerRepository, SharedCustomerRepository};

pub struct CustomerRepositoryImpl {
    db_pool: PgPool,
}

impl CustomerRepositoryImpl {
    pub fn creation(db_pool: PgPool) -> SharedCustomerRepository {
        Arc::new(Self { db_pool })
    }
}
#[async_trait]
impl CustomerRepository for CustomerRepositoryImpl {
    async fn find_by_id(&self, id: i32) -> Result<Customer, sqlx::Error> {
        let customer = sqlx::query_as::<_, Customer>("SELECT * FROM customer WHERE id = $1")
            .bind(id)
            .fetch_one(&self.db_pool)
            .await?;

        Ok(customer)
    }

    async fn find_by_identification_number(&self, identification_number: String) -> Result<Customer, sqlx::Error>{
        let customer = sqlx::query_as::<_, Customer>(
            "SELECT * FROM customer WHERE identification_number = $1"
        )
        .bind(identification_number)
        .fetch_one(&self.db_pool)
        .await?;

        Ok(customer)
        
    }
    async fn find_all(&self) -> Result<Vec<Customer>, sqlx::Error> {
        let customers = sqlx::query_as::<_, Customer>(
            "SELECT * FROM customer ORDER BY created_at DESC"
        )
        .fetch_all(&self.db_pool)
        .await?;
        Ok(customers)
    }
    async fn insert(&self, customer: Customer) -> Result<i32, sqlx::Error> {
        let result = sqlx::query_as::<_, Customer>(
            "INSERT INTO customer (identification_number, firstname, lastname) VALUES ($1, $2, $3)  RETURNING *"
        )
        .bind(customer.identification_number)
        .bind(customer.firstname)
        .bind(customer.lastname)
        .fetch_one(&self.db_pool)
        .await?;
        
        Ok(result.id.unwrap())
    }
    async fn update(&self, customer: Customer) -> Result<Customer, sqlx::Error> {
        let updated_customer = sqlx::query_as::<_, Customer>(
            "UPDATE customer SET identification_number = $2, firstname = $3, lastname = $4, updated_at = $5 WHERE id = $1"
        )
        .bind(customer.id.unwrap())
        .bind(customer.identification_number)
        .bind(customer.firstname)
        .bind(customer.lastname)
        .bind(customer.updated_at)
        .fetch_one(&self.db_pool)
        .await?;

        Ok(updated_customer)
    }
    async fn delete(&self, id: i32) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM customer WHERE id $1")
        .bind(id)
        .fetch_one(&self.db_pool)
        .await?;
        Ok(())
    }
}
