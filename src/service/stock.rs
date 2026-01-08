use tower::{
    common::{ApiMethod, App},
    stock_model::{resource::StockResource, stock::*},
    tauri_web::prelude::*,
};

pub async fn async_list_stock() -> Result<Vec<StockListItem>, ApiError> {
    async_http_and(
        App::TowerStockServer,
        "get",
        &StockResource::Stock.path(ApiMethod::List),
        empty_req(),
    )
    .await
}

pub async fn async_list_stock_by_kh(
    kh_code: Option<String>,
) -> Result<Vec<StockListItem>, ApiError> {
    if kh_code.is_none() {
        return Ok(vec![]);
    }
    async_http_and(
        App::TowerStockServer,
        "get",
        &StockResource::Stock.path(format!(
            "/{}{}",
            kh_code.unwrap(),
            ApiMethod::List.to_string()
        )),
        empty_req(),
    )
    .await
}
pub async fn async_add_stock(req: AddStockReq) -> Result<i32, ApiError> {
    async_http_and(
        App::TowerStockServer,
        "post",
        &StockResource::Stock.path(ApiMethod::Insert),
        req,
    )
    .await
}

pub async fn async_update_stock(req: UpdateStockReq) -> Result<(), ApiError> {
    async_http_and(
        App::TowerStockServer,
        "post",
        &StockResource::Stock.path(ApiMethod::UpdateById),
        req,
    )
    .await
}
