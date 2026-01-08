use super::*;
use leptos::prelude::*;
use tower::stock_model::stock::StockListItem;

#[component]
pub fn PositionPane() -> impl IntoView {
    let state = PositionState::new();
    provide_context(state);
    view! {
        <div class="flex gap-4">
            <StockTable class="bg-base-200" />
            {move || { state.current_stock.get().map(|stock| view! { <CalcuPane stock /> }) }}
        </div>
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PositionState {
    pub current_stock: RwSignal<Option<StockListItem>>,
}
impl PositionState {
    pub fn new() -> Self {
        Self {
            current_stock: RwSignal::new(None),
        }
    }

    pub fn current_stock(&self) -> StockListItem {
        self.current_stock.get_untracked().unwrap()
    }
}
