use tower::{
    common::{ApiMethod, App},
    stock_model::{
        resource::StockResource,
        stock_position::{LoadStockPositionResp, SaveStockPositionReq},
    },
    tauri_web::prelude::*,
};

pub async fn async_load_stock_position_by_id(
    stock_id: i32,
) -> Result<Option<LoadStockPositionResp>, ApiError> {
    async_http_and(
        App::TowerStockServer,
        "get",
        &StockResource::StockPosition.path(ApiMethod::LoadById(stock_id.to_string())),
        empty_req(),
    )
    .await
}
pub async fn async_save_stock_position(req: SaveStockPositionReq) -> Result<(), ApiError> {
    async_http_and(
        App::TowerStockServer,
        "post",
        &StockResource::StockPosition.path("/save"),
        req,
    )
    .await
}
