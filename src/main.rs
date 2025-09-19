use axum::{http::Method, Router, routing::{post,get,put,delete}};
use pawnshop_clean_architecture_v1::{
    database, 
    setting::Setting,
    handles::{
        customer::{create_customer, get_all_customer, update_customer, delete_customer, get_customer}
    },
    repositories::{
        customer_impl::CustomerRepositoryImpl,
    },
    time_helper::TimerHelper,
    usecases::{
        customer::CustomerUsecase
    }
};
use std::{net::SocketAddr, sync::Arc};
use tokio::net::TcpListener;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;
#[tokio::main] //tokio สำหรับจัดการ Concurrency Programing แบบ Async-Await ใน Rust
async fn main() {

    //ถ้าไม่กำหนดการแสดงผลของ info ใน cmd ที่รันโปรแกรมจะไม่เห็น info!()
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    let setting = Setting::new().unwrap(); // เพื่อกำหนดคค่าให้ Database และ Server ก่อน
    info!("setting has been loaded");

    let db_pool = database::conn_getting(Arc::clone(&setting)).await.unwrap();
    info!("database connection has been established");

    //สร้าง dependencies
    let customer_repository = CustomerRepositoryImpl::creation(db_pool.clone());
    let timer_helper = TimerHelper::Directly.creation();

    let customer_usecase = CustomerUsecase::creation(Arc::clone(&customer_repository), Arc::clone(&timer_helper));
    let app = Router::new()
        .layer(
            CorsLayer::new()
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::PUT,
                    Method::PATCH,
                    Method::DELETE
                ])
                .allow_origin(Any)
        )
        .route("/customer", 
                post({
                    let usecase = Arc::clone(&customer_usecase);
                    move |body| create_customer(body, usecase)
                })
                .get({
                    let usecase = Arc::clone(&customer_usecase);
                    move || get_all_customer(usecase)
                })
        )
        .route(
            "/customer/:id",
            get({
                let usecase = Arc::clone(&customer_usecase);
                move |path| get_customer(path, usecase)
            })
            .put({
                let usecase = Arc::clone(&customer_usecase);
                move |path, body| update_customer(path, body, usecase)
            })
            .delete({
                let usecase = Arc::clone(&customer_usecase);
                move |path| delete_customer(path, usecase)
            })
        )
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0,0,0,0], setting.server.port as u16));
    let listener = TcpListener::bind(addr).await.unwrap();

    info!("Server running on port {}", setting.server.port as u16);
    axum::serve(listener, app).await.unwrap();
}
