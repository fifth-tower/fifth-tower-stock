use super::*;
use crate::service::stock::async_list_stock;
use leptos::prelude::*;
use tower::{stock_model::stock::StockListItem, tauri_web::prelude::*};

#[component]
pub(crate) fn StockTable(#[prop(into,default="".into())] class: String) -> impl IntoView {
    let stock_resource = LocalResource::new(move || async_list_stock());
    view! {
        <div class=format!("flex flex-col gap-4 rounded-box {}", class)>
            <table class="table">
                <thead>
                    <tr>
                        <th></th>
                        <th>股票</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    <Suspense fallback=move || {
                        view! {
                            <span class="self-center loading loading-spinner loading-xl"></span>
                        }
                    }>
                        {move || {
                            stock_resource
                                .to_view(|list| {
                                    list.into_iter()
                                        .enumerate()
                                        .map(|(index, item)| {
                                            view! {
                                                <tr>
                                                    <th>{index + 1}</th>
                                                    <td>
                                                        <div class="font-bold">{item.stock_name.clone()}</div>
                                                        <div class="text-sm opacity-50">
                                                            {format!("{} {}", item.stock_code, item.kh_code)}
                                                        </div>
                                                    </td>
                                                    <td>
                                                        <div class="flex gap-1 items-center">
                                                            <SelectButton item=item.clone() />
                                                        </div>
                                                    </td>
                                                </tr>
                                            }
                                        })
                                        .collect_view()
                                        .into_any()
                                })
                        }}
                    </Suspense>
                </tbody>
            </table>
        </div>
    }
}

#[component]
pub fn SelectButton(#[prop(into)] item: Signal<StockListItem>) -> impl IntoView {
    let state = expect_context::<PositionState>();
    view! {
        <button
            class="btn btn-xs"
            on:click=move |_| {
                state.current_stock.set(Some(item.get_untracked()));
            }
        >
            选择
        </button>
    }
}
