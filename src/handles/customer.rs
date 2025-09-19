use std::sync::Arc;
use axum::{
    extract::Path,
    http::StatusCode,
    response::IntoResponse,
    Json
};
use crate::{
    models::customer::{CustomerCreating, CustomerUpdating},
    usecases::customer::CustomerUsecase
};

//CREATE - POST /customer
pub async fn create_customer(Json(body): Json<CustomerCreating>, customer_usecase: Arc<CustomerUsecase>) -> impl IntoResponse{
    match customer_usecase.create(body).await {
        Ok(customer) => (StatusCode::CREATED, Json(customer)).into_response(),
        Err(e) => e.error().into_response()
    }
}

pub async fn get_customer(Path(id): Path<i32>, customer_usecase: Arc<CustomerUsecase>) -> impl IntoResponse{
    match customer_usecase.get_by_id(id).await{
        Ok(customer) => (StatusCode::OK, Json(customer)).into_response(),
        Err(e) => e.error().into_response(),
    }
}

//READ (Get All) - GET /customer
pub async fn get_all_customer(customer_usecase: Arc<CustomerUsecase>) -> impl IntoResponse{
    match customer_usecase.get_all().await{
        Ok(customer) => (StatusCode::OK, Json(customer)).into_response(),
        Err(e) => e.error().into_response()
    }
}

pub async fn update_customer(Path(id): Path<i32>, Json(body): Json<CustomerUpdating>, customer_usecase: Arc<CustomerUsecase>) -> impl IntoResponse {
    match customer_usecase.update(id, body).await{
        Ok(customer)=> (StatusCode::OK, Json(customer)).into_response(),
        Err(e) => e.error().into_response()
    }
}

pub async fn delete_customer(Path(id) : Path<i32>, customer_usecase: Arc<CustomerUsecase>) -> impl IntoResponse{
    match customer_usecase.delete(id).await{
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => e.error().into_response(),
    }
}