use leptos::prelude::*;
use leptos_router::{components::*, path};

use tower::{
    common::App,
    tauri_web::{
        page::component::{Header, LeftSideBar},
        AppState,
    },
    web::component::OpTip,
    web_model::MenuData,
};

use crate::page::{PositionPane, PricePane, StockPane};

#[component]
pub fn App() -> impl IntoView {
    let state = AppState::new();
    provide_context(state);
    state.startup();

    view! {
        <Router>
            <div class="flex gap-4">
                <LeftSideBar current_app=App::TowerStockWebsite menus=get_menus() />
                <div class="flex relative flex-col gap-2 w-full">
                    <Header />
                    <OpTip content=state.op_tip />
                    <Routes fallback=|| "即将上线.">
                        <Route path=path!("/price") view=PricePane />
                        <Route path=path!("/stock") view=StockPane />
                        <Route path=path!("/position") view=PositionPane />
                    </Routes>
                </div>
            </div>
        </Router>
    }
}

fn get_menus() -> MenuData {
    MenuData::new("/", "股票助手", icondata::AiHeartOutlined)
        .add_child_menu(MenuData::new("/", "看板", icondata::AiDashboardOutlined))
        .add_child_menu(
            MenuData::new("", "我的", icondata::AiCrownOutlined)
                .add_child_menu(MenuData::new("/stock", "股票", icondata::AiKeyOutlined))
                .to_owned(),
        )
        .add_child_menu(
            MenuData::new("", "工具", icondata::AiCalculatorOutlined)
                .add_child_menu(MenuData::new(
                    "/price",
                    "买卖",
                    icondata::AiPayCircleOutlined,
                ))
                .add_child_menu(MenuData::new(
                    "/position",
                    "仓位",
                    icondata::AiTableOutlined,
                ))
                .to_owned(),
        )
        .to_owned()
}
