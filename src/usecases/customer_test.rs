#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use mockall::predicate::eq;
    use crate::{
        entities::customer::Customer as CustomerEntity,
        models::customer::{Customer, CustomerCreating, CustomerUpdating},
        repositories::customer::MockCustomerRepository,
        time_helper::TimerHelper,
        usecases::customer::CustomerUsecase,
    };

    #[tokio::test]
    async fn customer_create_test(){
        let mut customers_repository_mock = MockCustomerRepository::new();
        let timer_helper = TimerHelper::Mock.creation();

        //เตรียมข้อมูล Input
        let req = CustomerCreating{
            identification_number: "1229900720209".to_string(),
            firstname: "NATTAVAT".to_string(),
            lastname: "BOONROD".to_string()
        };

        //Mock Setup 1: กำหนดพฤติกรรมของ find_by_identification
        // จำลองสถานการณ์ที่ไม่พบบัตรประชาชนนี้ในระบบ (เพื่อให้เพิ่มได้)
        customers_repository_mock
            .expect_find_by_identification_number()//คาดหวังให้มีการเรียก find_by_identification_number
            .with(eq(req.identification_number.clone()))//ด้วยพารามิเตอร์ที่ตรงกับชื่อที่ต้องการเพิ่ม
            .times(1) //เรียกครั้งเดียวเท่านั้น
            .returning(|_| Box::pin(async{Err(sqlx::Error::RowNotFound)})); //ส่งกลับหากไม่พบข้อมูล

        //Mock Setup 2: กำหนดพฤติกรรมของ insert()
        //จำลองการบันทุกข้อมูลใหม่สำเร็จและได้ ID = 1 กลับมา
        customers_repository_mock
            .expect_insert()
            .with(eq(CustomerEntity::new(
                req.identification_number.clone(),
                req.firstname.clone(),
                req.lastname.clone(),
                Arc::clone(&timer_helper),
            )))
            .returning(|_| Box::pin(async {Ok(1)})); // ส่งกลับ ID = 1(สำเร็จ)

        //Mock Setup3: กำหนดพฤติกรรมของ find_by_id()
        //จำลองการดึงข้อมูลที่เพิ่งบันทึกกลับมาเพื่อยืนยัน
        customers_repository_mock
            .expect_find_by_id()
            .with(eq(1))
            .times(1)
            .returning(|_| {
                Box::pin(
                    async{
                        let t = TimerHelper::Mock.creation();
                        Ok(CustomerEntity{
                            id: Some(1),
                            identification_number: "1229900720209".to_string(),
                            firstname: "NATTAVAT".to_string(),
                            lastname: "BOONROD".to_string(),
                            created_at: t.now(),
                            updated_at: t.now(),
                        })
                    }
                )
            });
        // สร้าง use case พร้อม Mock dependencies
        let customer_usecase = CustomerUsecase::creation(Arc::new(customers_repository_mock), timer_helper);

        //ทดสอบการเรียกใช้งาน Use Case
        let result = match customer_usecase.create(req).await{
            Ok(customer) => customer,
            Err(_) => panic!("create error"),
        };

        //ตรวจสอบว่าได้ ID กลับมา
        let id = match Some(result.id){
            Some(id) => id,
            None => panic!("id is None")
        };

        //Assertions: ตรวจสอบผลลัพธ์
        assert_eq!(result.id, id);
        assert_eq!(result.firstname, "NATTAVAT");
        assert_eq!(result.lastname, "BOONROD");
        assert_eq!(result.identification_number, "1229900720209");
    }
}