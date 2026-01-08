use super::*;
use crate::service::kh_securities::*;
use leptos::prelude::*;
use tower::{stock_model::kh_securities::KhSecuritiesListItem, tauri_web::prelude::*};

#[component]
pub(crate) fn KhTable(#[prop(into,default="".into())] class: String) -> impl IntoView {
    let state = expect_context::<KhState>();
    let kh_resource = LocalResource::new(move || async_list_kh());
    view! {
        <div class=format!("flex flex-col gap-4 rounded-box {}", class)>
            <table class="table">
                <thead>
                    <tr>
                        <th></th>
                        <th>开户行</th>
                        <th>
                            操作
                            <button
                                class="ml-4 btn btn-xs"
                                on:click=move |_| {
                                    state.open_add_kh.set(true);
                                }
                            >
                                新增
                            </button>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    <Suspense fallback=move || {
                        view! {
                            <span class="self-center loading loading-spinner loading-xl"></span>
                        }
                    }>
                        {move || {
                            kh_resource
                                .to_view(|list| {
                                    list.into_iter()
                                        .enumerate()
                                        .map(|(index, item)| {
                                            view! {
                                                <tr>
                                                    <th>{index + 1}</th>
                                                    <td>
                                                        <div class="font-bold">{item.kh_name.clone()}</div>
                                                        <div class="text-sm opacity-50">{item.kh_code.clone()}</div>
                                                    </td>
                                                    <td>
                                                        <div class="flex gap-1 items-center">
                                                            <SelectButton item=item.clone() />
                                                            <UpdateButton item=item.clone() />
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
        <Show when=move || { state.open_add_kh.get() } fallback=|| view! {}>
            <Dialog open=state.open_add_kh title="新增开户行">
                <AddKhForm open=state.open_add_kh kh_resource />
            </Dialog>
        </Show>
        <Show
            when=move || { state.current_kh.get().is_some() && state.open_update_kh.get() }
            fallback=|| view! {}
        >
            <Dialog open=state.open_update_kh title="修改开户行">
                <UpdateKhForm open=state.open_update_kh kh_resource />
            </Dialog>
        </Show>
    }
}

#[component]
pub fn SelectButton(#[prop(into)] item: Signal<KhSecuritiesListItem>) -> impl IntoView {
    let state = expect_context::<KhState>();
    view! {
        <button
            class="btn btn-xs"
            on:click=move |_| {
                state.current_kh.set(Some(item.get_untracked()));
            }
        >
            选择
        </button>
    }
}

#[component]
pub fn UpdateButton(#[prop(into)] item: Signal<KhSecuritiesListItem>) -> impl IntoView {
    let state = expect_context::<KhState>();
    view! {
        <button
            class="btn btn-xs"
            on:click=move |_| {
                state.current_kh.set(Some(item.get_untracked()));
                state.open_update_kh.set(true)
            }
        >
            修改
        </button>
    }
}
