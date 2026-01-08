use leptos::{prelude::*, task::spawn_local};
use tower::{stock_model::stock::*, tauri_web::prelude::*};

use crate::{page::component::StatusSelect, service::stock::*};
#[component]
pub(crate) fn UpdateStockForm(
    open: RwSignal<bool>,
    stock_resource: WebResult<Vec<StockListItem>>,
    current_stock: RwSignal<Option<StockListItem>>,
) -> impl IntoView {
    let app_state = expect_context::<AppState>();
    let form = UpdateItemFormData::new(current_stock);
    let op_tiper = OpTiper::new();
    view! {
        <form on:submit=move |ev| {
            ev.prevent_default();
            let req = form.to_req();
            spawn_local(async move {
                let resp = async_update_stock(req).await;
                tip_or(
                    resp,
                    op_tiper.0,
                    |_| {
                        stock_resource.refetch();
                        open.set(false);
                        app_state.success("修改字典项成功。");
                    },
                );
            });
        }>
            <fieldset class="p-4 w-full fieldset">
                <label class="label">开户行代码</label>
                <input
                    type="text"
                    class="w-full input validator"
                    minlength="1"
                    maxlength="50"
                    disabled
                    required
                    prop:value=form.kh_code
                />
                <div class="flex">
                    <div>
                        <label class="label">股票代码</label>
                        <input
                            type="text"
                            class="w-full input validator"
                            pattern="^\\d+(\\.\\d+)?$"
                            title="请输入数字或小数"
                            required
                            bind:value=form.stock_code
                        />
                        <p class="validator-hint">必须输入</p>
                    </div>
                    <div>
                        <label class="label">股票名称</label>
                        <input
                            type="text"
                            class="w-full input validator"
                            minlength="1"
                            maxlength="50"
                            required
                            bind:value=form.stock_name
                        />
                        <p class="validator-hint">必须输入</p>
                    </div>
                </div>

                <div class="flex">
                    <div>
                        <label class="label">持仓数</label>
                        <input
                            type="text"
                            class="w-full input validator"
                            minlength="1"
                            maxlength="50"
                            required
                            bind:value=form.num
                        />
                        <p class="validator-hint">必须输入</p>
                    </div>
                    <div>
                        <label class="label">成本价</label>
                        <input
                            type="text"
                            class="w-full input validator"
                            minlength="1"
                            maxlength="50"
                            required
                            bind:value=form.cost
                        />
                        <p class="validator-hint">必须输入</p>
                    </div>
                </div>
                <label class="label">是否有效</label>
                <StatusSelect selected=form.status placeholder="是否有效" />
                <label class="mt-4 mb-2 label">备注</label>
                <textarea
                    class="w-full textarea validator"
                    maxlength="500"
                    on:input:target=move |ev| { form.remark.set(ev.target().value()) }
                >
                    {move || form.remark.get()}
                </textarea>
                <OpTip content=op_tiper.0 />
                <button class="mt-4 btn btn-neutral" type="submit">
                    确定
                </button>
            </fieldset>
        </form>
    }
}

struct UpdateItemFormData {
    stock_id: Signal<i32>,
    user_id: Signal<String>,
    kh_code: Signal<String>,
    stock_code: RwSignal<String>,
    stock_name: RwSignal<String>,
    cost: RwSignal<String>,
    num: RwSignal<String>,
    remark: RwSignal<String>,
    status: RwSignal<YesNo>,
}
impl UpdateItemFormData {
    fn new(item: RwSignal<Option<StockListItem>>) -> Self {
        let item = item.get_untracked().unwrap();
        Self {
            stock_id: Signal::from(item.stock_id),
            user_id: Signal::from(item.user_id),
            kh_code: Signal::from(item.kh_code),
            stock_code: RwSignal::new(item.stock_code),
            stock_name: RwSignal::new(item.stock_name),
            cost: RwSignal::new(item.cost.to_string()),
            num: RwSignal::new(item.num.to_string()),
            remark: RwSignal::new(item.remark.unwrap_or_default()),
            status: RwSignal::new(item.status),
        }
    }
    fn to_req(&self) -> UpdateStockReq {
        UpdateStockReq {
            stock_id: self.stock_id.get_untracked(),
            user_id: self.user_id.get_untracked(),
            stock_name: self.stock_name.get_untracked(),
            kh_code: self.kh_code.get_untracked(),
            cost: self.cost.get_untracked().parse().unwrap_or_default(),
            num: self.num.get_untracked().parse().unwrap_or_default(),
            remark: str_to_option(self.remark.get_untracked()),
            status: self.status.get_untracked(),
        }
    }
}
