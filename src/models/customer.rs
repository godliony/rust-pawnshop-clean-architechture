use crate::{entities::customer::Customer as CustomerEntity, time_helper::IntoTimerHelperShared};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Customer {
    pub id: i32,
    pub identification_number: String,
    pub firstname: String,
    pub lastname: String,
}

impl Customer {
    pub fn to_entity(&self, t: IntoTimerHelperShared) -> CustomerEntity {
        CustomerEntity::new(
            self.identification_number.clone(),
            self.firstname.clone(),
            self.lastname.clone(),
            t,
        )
    }
}

// API Request Model for Creating
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct CustomerCreating{
        pub identification_number: String,
        pub firstname: String,
        pub lastname: String,
}   

impl CustomerCreating {
    pub fn to_entity(&self, t: IntoTimerHelperShared) -> CustomerEntity {
        CustomerEntity::new(
            self.identification_number.clone(), 
            self.firstname.clone(), 
            self.lastname.clone(), 
            t)
    }
}
#[derive(Serialize,Deserialize,Clone, PartialEq)]
pub struct CustomerUpdating{
    pub identification_number: Option<String>,
    pub firstname: Option<String>,
    pub lastname: Option<String>
}