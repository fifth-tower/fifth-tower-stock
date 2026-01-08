use super::*;
use leptos::prelude::*;
use tower::stock_model::{kh_securities::KhSecuritiesListItem, *};

#[component]
pub fn StockPane() -> impl IntoView {
    let state = KhState::new();
    provide_context(state);
    view! {
        <div class="flex gap-4">
            <KhTable class="flex-none w-64 bg-base-200 " />
            <Show when=move || { state.current_kh.get().is_some() } fallback=|| view! {}>
                <StockTable class="bg-base-200"/>
            </Show>
        </div>
    }
}

#[derive(Clone, Copy)]
pub(crate) struct KhState {
    pub current_kh: RwSignal<Option<KhSecuritiesListItem>>,
    pub open_add_kh: RwSignal<bool>,
    pub open_update_kh: RwSignal<bool>,
    pub target_kh: RwSignal<Option<KhSecuritiesListItem>>,
}
impl KhState {
    pub fn new() -> Self {
        Self {
            current_kh: RwSignal::new(None),
            open_add_kh: RwSignal::new(false),
            open_update_kh: RwSignal::new(false),
            target_kh: RwSignal::new(None),
        }
    }
}
