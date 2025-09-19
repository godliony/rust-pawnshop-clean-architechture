use chrono::NaiveDateTime;

use crate::{time_helper::IntoTimerHelperShared, models::customer::Customer as CustomerModel};
use crate::models::error::IntoErrorResponse;
#[derive(Debug, Clone, sqlx::FromRow, PartialEq)]
pub struct Customer {
    pub id: Option<i32>,
    pub identification_number: String,
    pub firstname: String,
    pub lastname: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

impl Customer {
    pub fn new(identification_number: String, firstname: String, lastname: String, t: IntoTimerHelperShared) -> Self{
        Self{
            id: None,
            identification_number,
            firstname,
            lastname,
            created_at: t.now(),
            updated_at: t.now(),
        }
    }

    pub fn update(&mut self, t: IntoTimerHelperShared){
        self.updated_at = t.now();
    }

    pub fn to_model(&self) -> Result<CustomerModel, Box<dyn IntoErrorResponse>>{
        Ok(CustomerModel {
            id: self.id.unwrap(),
            identification_number: self.identification_number.to_string(),
            firstname: self.firstname.to_string(),
            lastname: self.lastname.to_string(),
        })
    }
}