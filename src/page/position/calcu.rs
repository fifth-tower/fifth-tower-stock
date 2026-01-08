use crate::service::stock_position::{async_load_stock_position_by_id, async_save_stock_position};

use super::*;
use leptos::{prelude::*, task::spawn_local};
use rust_decimal::{dec, Decimal};
use tower::{
    stock_model::{
        stock::StockListItem,
        stock_position::{LoadStockPositionResp, SaveStockPositionReq},
    },
    tauri_web::prelude::*,
    web::common::WebResultExt,
};

#[component]
pub(crate) fn CalcuPane(stock: StockListItem) -> impl IntoView {
    let position_resource =
        LocalResource::new(move || async_load_stock_position_by_id(stock.stock_id));
    move || {
        position_resource.to_view(|p| {
            let form = CalcuFormData::new(stock.clone(), p.clone());
            view! {
                <CalcuForm stock=stock.clone() position=p.clone() blank=false />
                <CalcuForm stock=stock.clone() position=None blank=true />
            }
            .into_any()
        })
    }
}

#[component]
fn CalcuForm(
    position: Option<LoadStockPositionResp>,
    #[prop(into)] stock: Signal<StockListItem>,
    blank: bool,
) -> impl IntoView {
    let form = CalcuFormData::new(stock.get_untracked(), position);
    let app_state = expect_context::<AppState>();
    move || {
        view! {
            <form on:submit=move |ev| {
                ev.prevent_default();
                let req = form.to_req();
                spawn_local(async move {
                    let resp = async_save_stock_position(req).await;
                    tip(
                        resp,
                        &app_state,
                        |_| {
                            app_state.success("保存成功。");
                        },
                    );
                });
            }>
                <fieldset class="p-4 border fieldset bg-base-200 border-base-300 rounded-box">
                    <legend class="fieldset-legend">{stock.get_untracked().stock_name}</legend>
                    <div class="flex gap-4 items-center">
                        <div>
                            <label class="mr-2 label">空仓价</label>
                            <label class="w-28 input-sm input validator">
                                <input
                                    type="text"
                                    placeholder="请输入"
                                    class="grow"
                                    required
                                    pattern="^\\d+(\\.\\d+)?$"
                                    title="请输入数字或小数"
                                    bind:value=form.empty_price
                                />
                                <kbd class="kbd kbd-sm">元</kbd>
                            </label>
                            <p class="validator-hint">请输入数字或小数</p>
                        </div>
                        <div>
                            <label class="mr-2 label">满仓价</label>
                            <label class="w-28 input input-sm validator">
                                <input
                                    type="text"
                                    placeholder="请输入"
                                    class="grow"
                                    required
                                    pattern="^\\d+(\\.\\d+)?$"
                                    title="请输入数字或小数"
                                    bind:value=form.full_price
                                />
                                <kbd class="kbd kbd-sm">元</kbd>
                            </label>
                            <p class="validator-hint">请输入数字或小数</p>
                        </div>
                        <div>
                            <label class="mr-2 label">层数</label>
                            <label class="w-24 input input-sm validator">
                                <input
                                    type="text"
                                    placeholder="请输入"
                                    class="grow"
                                    required
                                    min=1
                                    max=50
                                    pattern="^\\d+$"
                                    title="请输入数字,1-50"
                                    bind:value=form.layer
                                />
                                <kbd class="kbd kbd-sm">层</kbd>
                            </label>
                            <p class="validator-hint">请输入数字,1-50</p>
                        </div>
                        <Show when=move || !blank>
                            <div>
                                <button class="btn btn-xs btn-neutral" type="submit">
                                    保存
                                </button>
                                <p class="validator-hint">请输入</p>
                            </div>
                        </Show>
                    </div>
                    {move || {
                        form.display_refer()
                            .then(|| {
                                view! {
                                    <Refer form num=stock.get_untracked().num />
                                }
                            })
                    }}
                </fieldset>
            </form>
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CalcuFormData {
    pub stock: Signal<StockListItem>,
    pub full_price: RwSignal<String>,
    pub empty_price: RwSignal<String>,
    pub layer: RwSignal<String>,
}
impl CalcuFormData {
    fn new(stock: StockListItem, pos: Option<LoadStockPositionResp>) -> Self {
        match pos {
            Some(pos) => {
                let full_price = RwSignal::new(pos.full_price.to_string());
                let empty_price = RwSignal::new(pos.empty_price.to_string());
                let layer = RwSignal::new(pos.layer.to_string());
                Self {
                    stock: Signal::from(stock),
                    full_price,
                    empty_price,
                    layer,
                }
            }
            None => {
                let full_price = RwSignal::new("".to_string());
                let empty_price = RwSignal::new("".to_string());
                let layer = RwSignal::new("".to_string());
                Self {
                    stock: Signal::from(stock),
                    full_price,
                    empty_price,
                    layer,
                }
            }
        }
    }
    pub fn to_req(&self) -> SaveStockPositionReq {
        SaveStockPositionReq {
            stock_id: self.stock.get_untracked().stock_id,
            full_price: self.full_price.get_untracked().parse().unwrap_or_default(),
            empty_price: self.empty_price.get_untracked().parse().unwrap_or_default(),
            layer: self.layer.get_untracked().parse().unwrap_or_default(),
        }
    }
    pub fn display_refer(&self) -> bool {
        let full_price: Decimal = self.full_price.get().parse().unwrap_or_default();
        let empty_price: Decimal = self.empty_price.get().parse().unwrap_or_default();
        let layer: i64 = self.layer.get().parse().unwrap_or_default();

        full_price > dec!(0) && empty_price > dec!(0) && layer > 0
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_str_to_filename() {
        println!("{:.2}", 0.005);
        println!("{:.2}", 0.0051);
        println!("{:.2}", 1.025);
        println!("{:.2}", 1.005);
        println!("{:.2}", 1.0251_f32 * 100_f32.round() / 100_f32);
        println!("{:.2}", 1.025_f32 * 100_f32.round() / 100_f32);
        println!("{}", 1.025_f32 * 100_f32.round() / 100_f32);
        println!("{:.2}", 1.025);
        println!("{:.2}", 1.0250);
        let x = 0.5_f32;
        println!("{}", x.round()); // 输出 1
        let x = 102.5_f32;
        println!("{}", x.round()); // 输出 1
    }
}
