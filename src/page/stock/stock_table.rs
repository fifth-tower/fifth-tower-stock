use super::*;
use crate::{page::KhState, service::stock::*};
use leptos::prelude::*;
use tower::tauri_web::prelude::*;

#[component]
pub(crate) fn StockTable(#[prop(into,default="".into())] class: String) -> impl IntoView {
    let state = expect_context::<KhState>();
    let stock_resource = LocalResource::new(move || {
        let kh_code = state.current_kh.get().map(|kh| kh.kh_code);
        async_list_stock_by_kh(kh_code)
    });
    let open_add = RwSignal::new(false);
    let open_update = RwSignal::new(false);
    let current_stock = RwSignal::new(None);
    view! {
        <div class="flex flex-col gap-4">
            <table class=format!("table {}",class)>
                <thead>
                    <tr>
                        <th></th>
                        <th>开户行代码</th>
                        <th>股票代码</th>
                        <th>股票名称</th>
                        <th>成本价</th>
                        <th>持仓数</th>
                        <th>备注</th>
                        <th>状态</th>
                        <th>创建时间</th>
                        <th>更新时间</th>
                        <th>
                            操作
                            <button
                                class="ml-4 btn btn-xs"
                                on:click=move |_| {
                                    open_add.set(true);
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
                            stock_resource
                                .to_view(|list| {
                                    list.into_iter()
                                        .enumerate()
                                        .map(|(index, item)| {
                                            let item = item.clone();
                                            view! {
                                                <tr>
                                                    <th>{index + 1}</th>
                                                    <td>{item.kh_code.clone()}</td>
                                                    <td>{item.stock_code.clone()}</td>
                                                    <td>{item.stock_name.clone()}</td>
                                                    <td>{item.cost.to_string()}</td>
                                                    <td>{item.num}</td>
                                                    <td>{item.remark.clone()}</td>
                                                    <td>{item.status.label()}</td>
                                                    <td>{from_secs_and_default(item.created)}</td>
                                                    <td>
                                                        {item
                                                            .updated
                                                            .map_or(
                                                                "".to_string(),
                                                                |updated| { from_secs_and_default(updated) },
                                                            )}
                                                    </td>
                                                    <td>
                                                        <button
                                                            class="btn btn-xs"
                                                            on:click=move |_| {
                                                                current_stock.set(Some(item.clone()));
                                                                open_update.set(true)
                                                            }
                                                        >
                                                            修改
                                                        </button>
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
        <Show when=move || { open_add.get() } fallback=|| view! {}>
            <Dialog open=open_add title="新增股票">
                <AddStockForm open=open_add stock_resource />
            </Dialog>
        </Show>
        <Show
            when=move || { current_stock.get().is_some() && open_update.get() }
            fallback=|| view! {}
        >
            <Dialog open=open_update title="修改股票">
                <UpdateStockForm open=open_update stock_resource current_stock />
            </Dialog>
        </Show>
    }
}
