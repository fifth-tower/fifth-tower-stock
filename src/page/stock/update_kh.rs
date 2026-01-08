use leptos::{prelude::*, task::spawn_local};
use tower::{stock_model::kh_securities::*, tauri_web::prelude::*};

use crate::{
    page::{component::StatusSelect, KhState},
    service::kh_securities::*,
};

#[component]
pub(crate) fn UpdateKhForm(
    open: RwSignal<bool>,
    kh_resource: WebResult<Vec<KhSecuritiesListItem>>,
) -> impl IntoView {
    let app_state = expect_context::<AppState>();
    let state = expect_context::<KhState>();
    let form = UpdateKhFormData::new(state.current_kh.get_untracked().unwrap());
    let op_tiper = OpTiper::new();
    view! {
        <form on:submit=move |ev| {
            ev.prevent_default();
            let req = form.to_req();
            spawn_local(async move {
                let resp = async_update_kh(req).await;
                tip_or(
                    resp,
                    op_tiper.0,
                    |_| {
                        kh_resource.refetch();
                        open.set(false);
                        app_state.success("新增开户行成功。");
                    },
                );
            });
        }>
            <fieldset class="p-4 w-full fieldset">
                <div class="flex">
                    <div>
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
                    </div>
                    <div>
                        <label class="label">开户行名称</label>
                        <input
                            type="text"
                            class="w-full input validator"
                            minlength="1"
                            maxlength="50"
                            required
                            bind:value=form.kh_name
                        />
                        <p class="validator-hint">必须输入</p>
                    </div>
                </div>
                <div class="flex gap-2">
                    <div>
                        <label class="label">手续费</label>
                        <label class="input validator">
                            <kbd class="kbd kbd-sm">万分之</kbd>
                            <input
                                type="text"
                                placeholder="请输入"
                                class="grow"
                                pattern="^\\d+(\\.\\d+)?$"
                                title="请输入数字或小数"
                                required
                                bind:value=form.commission
                            />
                        </label>
                        <p class="validator-hint">必须输入</p>
                    </div>
                    <div>
                        <label class="label">印花税</label>
                        <label class="input validator">
                            <kbd class="kbd kbd-sm">万分之</kbd>
                            <input
                                type="text"
                                placeholder="请输入"
                                class="grow"
                                pattern="^\\d+(\\.\\d+)?$"
                                title="请输入数字或小数"
                                required
                                bind:value=form.stamp_duty
                            />
                        </label>
                        <p class="validator-hint">必须输入</p>
                    </div>
                </div>
                <div class="flex gap-2">
                    <div>
                        <label class="label">过户费</label>
                        <label class="input validator">
                            <kbd class="kbd kbd-sm">万分之</kbd>
                            <input
                                type="text"
                                placeholder="请输入"
                                class="grow"
                                pattern="^\\d+(\\.\\d+)?$"
                                title="请输入数字或小数"
                                required
                                bind:value=form.transfer_fee
                            />
                        </label>
                        <p class="validator-hint">必须输入</p>
                    </div>
                    <div>
                        <label class="label">其它费用</label>
                        <label class="input validator">
                            <kbd class="kbd kbd-sm">万分之</kbd>
                            <input
                                type="text"
                                placeholder="请输入"
                                class="grow"
                                pattern="^\\d+(\\.\\d+)?$"
                                title="请输入数字或小数"
                                required
                                bind:value=form.other_fee
                            />
                        </label>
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

struct UpdateKhFormData {
    id: Signal<i32>,
    user_id: Signal<String>,
    kh_code: Signal<String>,
    kh_name: RwSignal<String>,
    commission: RwSignal<String>,
    stamp_duty: RwSignal<String>,
    transfer_fee: RwSignal<String>,
    other_fee: RwSignal<String>,
    remark: RwSignal<String>,
    status: RwSignal<YesNo>,
}
impl UpdateKhFormData {
    fn new(kh: KhSecuritiesListItem) -> Self {
        Self {
            id: Signal::from(kh.id),
            user_id: Signal::from(kh.user_id),
            kh_code: Signal::from(kh.kh_code),
            kh_name: RwSignal::new(kh.kh_name),
            commission: RwSignal::new(kh.commission.to_string()),
            stamp_duty: RwSignal::new(kh.stamp_duty.to_string()),
            transfer_fee: RwSignal::new(kh.transfer_fee.to_string()),
            other_fee: RwSignal::new(kh.other_fee.to_string()),
            remark: RwSignal::new(kh.remark.unwrap_or_default()),
            status: RwSignal::new(kh.status),
        }
    }
    fn to_req(&self) -> UpdateKhSecuritiesReq {
        UpdateKhSecuritiesReq {
            id: self.id.get_untracked(),
            user_id: self.user_id.get_untracked(),
            kh_name: self.kh_name.get_untracked(),
            commission: self.commission.get_untracked().parse().unwrap_or_default(),
            stamp_duty: self.stamp_duty.get_untracked().parse().unwrap_or_default(),
            transfer_fee: self
                .transfer_fee
                .get_untracked()
                .parse()
                .unwrap_or_default(),
            other_fee: self.other_fee.get_untracked().parse().unwrap_or_default(),
            remark: str_to_option(self.remark.get_untracked()),
            status: self.status.get_untracked(),
        }
    }
}
