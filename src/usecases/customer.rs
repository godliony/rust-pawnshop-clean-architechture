use crate::{
    models::{
        customer::{Customer, CustomerCreating, CustomerUpdating},
        error::{APIError, IntoErrorResponse},
    },
    repositories::customer::SharedCustomerRepository,
    time_helper::IntoTimerHelperShared,
};
use std::sync::Arc;

pub struct CustomerUsecase {
    customer_repository: SharedCustomerRepository,
    timer_helper: IntoTimerHelperShared,
}

impl CustomerUsecase {
    pub fn creation(
        customer_repository: SharedCustomerRepository,
        timer_helper: IntoTimerHelperShared,
    ) -> Arc<Self> {
        Arc::new(Self {
            customer_repository,
            timer_helper,
        })
    }

    //CREATE
    pub async fn create(
        &self,
        customer_data: CustomerCreating,
    ) -> Result<Customer, Box<dyn IntoErrorResponse>> {
        //ตรวจสอบว่ามี identification_number หรือไม่
        if let Ok(_) = self
            .customer_repository
            .find_by_identification_number(customer_data.identification_number.clone())
            .await
        {
            return Err(Box::new(APIError::CustomerAlreadyExists(
                customer_data.identification_number.clone(),
            )));
        }

        //สร้าง Entity และบันทึก
        let id = match self
            .customer_repository
            .insert(customer_data.to_entity(Arc::clone(&self.timer_helper)))
            .await
        {
            Ok(id) => id,
            Err(e) => return Err(Box::new(APIError::CustomerAddingError(e))),
        };

        //ดึงข้อมูลที่เพิ่งสร้างกลับมา
        let customer_entity = match self.customer_repository.find_by_id(id).await {
            Ok(r) => r,
            Err(_) => return Err(Box::new(APIError::CustomerNotFound(id))),
        };

        Ok(match customer_entity.to_model() {
            Ok(r) => r,
            Err(e) => return Err(e),
        })
    }

    pub async fn get_by_id(&self, id: i32) -> Result<Customer, Box<dyn IntoErrorResponse>>{
        let customer_entity = match self.customer_repository.find_by_id(id).await {
            Ok(r) => r,
            Err(_) => return Err(Box::new(APIError::CustomerNotFound(id))),
        };

        Ok(match customer_entity.to_model(){
            Ok(r) => r,
            Err(e) => return Err(e)
        })
    }

    pub async fn get_all(&self) -> Result<Vec<Customer>, Box<dyn IntoErrorResponse>>{
        let customer_entities = match self.customer_repository.find_all().await {
            Ok(r) => r,
            Err(e) => return Err(Box::new(APIError::CustomerAddingError(e)))
        };

        let mut customers = Vec::new();
        for entity in customer_entities {
            customers.push(match entity.to_model() {
                Ok(r) => r,
                Err(e) => return Err(e)
            })
        }

        Ok(customers)
    }

    pub async fn update(&self, id: i32, customer_data: CustomerUpdating) ->Result<Customer, Box<dyn IntoErrorResponse>>{
        //ดึงข้อมูลเดิม
        let mut customer_entity = match self.customer_repository.find_by_id(id).await {
            Ok(r) => r,
            Err(_) => return Err(Box::new(APIError::CustomerNotFound(id)))
        };

        //อัพเดทข้อมูล
        if let Some(identification_number) = customer_data.identification_number {
            customer_entity.identification_number = identification_number
        }
        if let Some(firstname) = customer_data.firstname{
            customer_entity.firstname = firstname;
        }
        if let Some(lastname) = customer_data.lastname {
            customer_entity.lastname = lastname
        }

        customer_entity.update(Arc::clone(&self.timer_helper));

        let updated_entity = match self.customer_repository.update(customer_entity).await {
            Ok(r) => r,
            Err(e) => return Err(Box::new(APIError::CustomerAddingError(e))),
        };

        Ok(match updated_entity.to_model() {
            Ok(r) => r,
            Err(e) => return Err(e)
        })

    }

    pub async fn delete(&self, id: i32) -> Result<(), Box<dyn IntoErrorResponse>>{
        //ตรวจสอบว่าข้อมูลมีอยู่หรือไม่
        match self.customer_repository.find_by_id(id).await{
            Ok(_) => {},
            Err(_) => return Err(Box::new(APIError::CustomerNotFound(id)))
        }

        // ลบ
        match self.customer_repository.delete(id).await {
            Ok(_) => Ok(()),
            Err(e) => return Err(Box::new(APIError::CustomerAddingError(e)))
        }
    }
}
