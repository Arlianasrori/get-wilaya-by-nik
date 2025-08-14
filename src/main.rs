use std::env;
use axum::{response::IntoResponse, Json, Router};
use axum::routing::get;
use dotenv;
use axum::response::Response;
use axum::extract::{Path,State};
use thiserror::Error;
use serde::{Deserialize, Serialize};
use axum::http::StatusCode;
use sqlx::sqlite::SqlitePool;
use sqlx::Row;

// mod insert_wilaya;
// use insert_wilaya::insert_all_wilaya;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok().expect("Failed to read .env file");
    
    let port : String = env::var("PORT").expect("failed to get env PORT");
    let host : String = env::var("HOST").expect("failed to get env HOST");
    
    let pool = SqlitePool::connect("sqlite://wilayah.db").await.expect("failed connect to database");
    // insert_all_wilaya(&pool).await;
    
    
    let listener = tokio::net::TcpListener::bind(format!("{}:{}",host,port)).await.expect("Failded to bind TCP listener");

    let router = Router::new()
    .route("/wilaya/{nik}", get(get_wilaya_by_nik))
    .with_state(pool.clone());
    axum::serve(listener, router).await.unwrap();
}


#[derive(Clone,Deserialize,Serialize)]
struct Wilaya {
    pub kecamatan : String,
    pub kabupaten : String,
    pub provinsi : String
}


#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ApiErrorResponse {
    message: Option<String>,
    #[serde(rename = "code")]
    status: u16,
}

impl ApiErrorResponse {
    pub(crate) fn send(status: u16, message: Option<String>) -> Response {
        return ApiErrorResponse { message, status }.into_response();
    }
}

impl IntoResponse for ApiErrorResponse {
    fn into_response(self) -> Response {
        (
            StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            Json(self),
        )
            .into_response()
    }
}

#[derive(Error,Debug)]
enum ApiError {
    #[error("{0:?}")]
    SomethingWentWrong((String, u16)),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::SomethingWentWrong((message, code)) => {
                ApiErrorResponse::send(code, Some(message))
            }
        }
    }
}


// #[axum::debug_handler]
async fn get_wilaya_by_nik(State(pool): State<SqlitePool>,Path(nik): Path<String>) -> Result<Json<Wilaya>,ApiError> {
    let prov_code = &nik[0..2];
    let kab_code = format!("{}.{}", &nik[0..2], &nik[2..4]);
    let kec_code = format!("{}.{}.{}", &nik[0..2], &nik[2..4], &nik[4..6]);

    println!("{}, {}, {}",prov_code,kab_code,kec_code);

    // Lookup provinsi
    let prov: String = sqlx::query("SELECT name FROM wilaya WHERE code = ?")
        .bind(prov_code)
        .fetch_one(&pool) // <- harus pakai &pool
        .await
        .map_err(|e| ApiError::SomethingWentWrong((e.to_string(), 500)))?
        .try_get("name")
        .map_err(|e| ApiError::SomethingWentWrong((e.to_string(), 500)))?;

    // Lookup kabupaten
    let kab: String = sqlx::query("SELECT name FROM wilaya WHERE code = ?")
        .bind(kab_code)
        .fetch_one(&pool)
        .await
        .map_err(|e| ApiError::SomethingWentWrong((e.to_string(), 500)))?
        .try_get("name")
        .map_err(|e| ApiError::SomethingWentWrong((e.to_string(), 500)))?;

    // Lookup kecamatan
    let kec: String = sqlx::query("SELECT name FROM wilaya WHERE code = ?")
        .bind(kec_code)
        .fetch_one(&pool)
        .await
        .map_err(|e| ApiError::SomethingWentWrong((e.to_string(), 500)))?
        .try_get("name")
        .map_err(|e| ApiError::SomethingWentWrong((e.to_string(), 500)))?;


    Ok(Json(Wilaya {
        provinsi: prov,
        kabupaten: kab,
        kecamatan: kec,
    }))
}
