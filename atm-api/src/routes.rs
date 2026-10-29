use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::json;

use crate::bank::{Account, Bank, BankError};

type SharedBank = Arc<Mutex<Bank>>;

#[derive(Deserialize)]
struct OpenAccount {
    owner: String,
}

#[derive(Deserialize)]
struct Transaction {
    amount: u64,
}

pub fn router() -> Router {
    Router::new()
        .route("/accounts", post(open_account))
        .route("/accounts/{id}", get(get_account))
        .route("/accounts/{id}/deposit", post(deposit))
        .route("/accounts/{id}/withdraw", post(withdraw))
        .with_state(SharedBank::default())
}

async fn open_account(
    State(bank): State<SharedBank>,
    Json(body): Json<OpenAccount>,
) -> (StatusCode, Json<Account>) {
    let account = bank.lock().unwrap().open_account(body.owner);
    (StatusCode::CREATED, Json(account))
}

async fn get_account(
    State(bank): State<SharedBank>,
    Path(id): Path<u64>,
) -> Result<Json<Account>, BankError> {
    let account = bank.lock().unwrap().account(id)?;
    Ok(Json(account))
}

async fn deposit(
    State(bank): State<SharedBank>,
    Path(id): Path<u64>,
    Json(body): Json<Transaction>,
) -> Result<Json<Account>, BankError> {
    let account = bank.lock().unwrap().deposit(id, body.amount)?;
    Ok(Json(account))
}

async fn withdraw(
    State(bank): State<SharedBank>,
    Path(id): Path<u64>,
    Json(body): Json<Transaction>,
) -> Result<Json<Account>, BankError> {
    let account = bank.lock().unwrap().withdraw(id, body.amount)?;
    Ok(Json(account))
}

impl IntoResponse for BankError {
    fn into_response(self) -> Response {
        let status = match self {
            BankError::AccountNotFound(_) => StatusCode::NOT_FOUND,
            BankError::InvalidAmount => StatusCode::UNPROCESSABLE_ENTITY,
            BankError::InsufficientFunds => StatusCode::CONFLICT,
        };
        (status, Json(json!({ "error": self.to_string() }))).into_response()
    }
}
