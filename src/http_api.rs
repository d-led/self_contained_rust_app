use actix::Addr;
use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

use crate::counter::{ApplyDelta, CounterActor, GetCount};

#[derive(Serialize, Deserialize)]
pub struct CountResponse {
    pub count: i64,
}

pub async fn get_count(counter: web::Data<Addr<CounterActor>>) -> impl Responder {
    match counter.send(GetCount).await {
        Ok(count) => HttpResponse::Ok().json(CountResponse { count }),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

pub async fn inc(counter: web::Data<Addr<CounterActor>>) -> impl Responder {
    match counter.send(ApplyDelta { delta: 1 }).await {
        Ok(count) => HttpResponse::Ok().json(CountResponse { count }),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

pub async fn dec(counter: web::Data<Addr<CounterActor>>) -> impl Responder {
    match counter.send(ApplyDelta { delta: -1 }).await {
        Ok(count) => HttpResponse::Ok().json(CountResponse { count }),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
