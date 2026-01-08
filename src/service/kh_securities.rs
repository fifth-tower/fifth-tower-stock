use tower::{
    common::{ApiMethod, App},
    stock_model::{kh_securities::*, resource::StockResource},
    tauri_web::prelude::*,
};

pub async fn async_list_kh() -> Result<Vec<KhSecuritiesListItem>, ApiError> {
    async_http_and(
        App::TowerStockServer,
        "get",
        &StockResource::KhSecurities.path(ApiMethod::List),
        empty_req(),
    )
    .await
}

pub async fn async_add_kh(req: AddKhSecuritiesReq) -> Result<i32, ApiError> {
    async_http_and(
        App::TowerStockServer,
        "post",
        &StockResource::KhSecurities.path(ApiMethod::Insert),
        req,
    )
    .await
}

pub async fn async_update_kh(req: UpdateKhSecuritiesReq) -> Result<(), ApiError> {
    async_http_and(
        App::TowerStockServer,
        "post",
        &StockResource::KhSecurities.path(ApiMethod::UpdateById),
        req,
    )
    .await
}

pub async fn async_load_kh_by_code(
    kh_code: String,
) -> Result<Option<KhSecuritiesListItem>, ApiError> {
    async_http_and(
        App::TowerStockServer,
        "get",
        &StockResource::KhSecurities.path(ApiMethod::LoadById(kh_code)),
        empty_req(),
    )
    .await
}
