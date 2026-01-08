use super::*;
use leptos::prelude::*;
use rust_decimal::{dec, Decimal};
use tower::{
    math::decimal::round_dp_str,
    stock_model::{kh_securities::KhSecuritiesListItem, stock::StockListItem},
};

#[component]
pub(crate) fn SubtractReferForm(stock: StockListItem, kh: KhSecuritiesListItem) -> impl IntoView {
    let form = SubtractReferFormData::new(stock, kh);
    let subtract_state = expect_context::<SubtractReferState>();

    Effect::watch(
        move || {
            (
                form.layer.get(),
                form.layer_stock.get(),
                form.layer_price.get(),
            )
        },
        move |(layer, layer_stock, layer_price), _, _| {
            let layer: Decimal = layer.parse().unwrap_or_default();
            let layer_stock: Decimal = layer_stock.parse().unwrap_or_default();
            let kh = form.kh.get_untracked();
            let total_money = layer * layer_stock * layer_price;

            let commission = total_money * kh.commission / dec!(10000);
            let stamp_duty = total_money * kh.stamp_duty / dec!(10000);
            let transfer_fee = total_money * kh.transfer_fee / dec!(10000);
            let other_fee = total_money * kh.other_fee / dec!(10000);
            let after_money = total_money - commission - stamp_duty - transfer_fee - other_fee;

            form.commission.set(commission);
            form.stamp_duty.set(stamp_duty);
            form.transfer_fee.set(transfer_fee);
            form.other_fee.set(other_fee);
            form.after_money.set(after_money);
        },
        false,
    );

    Effect::watch(
        move || {
            (
                subtract_state.layer.get(),
                subtract_state.price.get(),
                subtract_state.num.get(),
            )
        },
        move |(subtract_layer, subtract_price, subtract_num), _, _| {
            form.layer.set(round_dp_str(subtract_layer.to_owned(), 0));
            form.layer_price.set(subtract_price.clone());
            form.layer_stock
                .set(round_dp_str(subtract_num.to_owned(), 0));
        },
        false,
    );
    move || {
        view! {
            <fieldset class="flex flex-col gap-4">
                <div class="flex gap-4 items-center">
                    <div>
                        <label class="mr-2 label">层数</label>
                        <label class="w-28 input input-xs validator">
                            <input
                                type="text"
                                placeholder="请输入"
                                class="grow"
                                required
                                pattern="^\\d+$"
                                title="请输入数字"
                                bind:value=form.layer
                            />
                            <kbd class="kbd kbd-sm">层</kbd>
                        </label>
                    </div>
                    <div>
                        <label class="mr-2 label">每层</label>
                        <label class="w-28 input  input-xs validator">
                            <input
                                type="text"
                                placeholder="请输入"
                                class="grow"
                                required
                                pattern="^\\d+$"
                                title="请输入数字"
                                bind:value=form.layer_stock
                            />
                            <kbd class="kbd kbd-sm">股</kbd>
                        </label>
                    </div>
                    </div>

                <div class="flex gap-4 items-center">
                    <div>
                        <label class="mr-2 label">价格</label>
                        <label class="w-32">
                            {move|| format!("{}元", round_dp_str(form.layer_price.get(), 2))}
                        </label>
                    </div>
                    <div>
                        <label class="mr-2 label">减仓数</label>
                        <label class="w-32">
                            {move|| {
                                let layer:Decimal = form.layer.get().parse().unwrap();
                                let layer_stock:Decimal = form.layer_stock.get().parse().unwrap();
                                format!("{}股", round_dp_str(layer*layer_stock, 0))
                            }}
                        </label>
                    </div>
                    <div>
                        <label class="mr-2 label">成交金额</label>
                        <label class="w-32 ">
                            {move|| format!("{}元", round_dp_str(form.after_money.get(), 3))}
                        </label>
                    </div>
                </div>
                <div class="flex gap-4 items-center">
                    <div>
                        <label class="mr-2 label">手续费</label>
                        <label class="w-32">
                            {move|| format!("{}元", round_dp_str(form.commission.get(), 3))}
                        </label>
                    </div>
                    <div>
                        <label class="mr-2 label">印花税</label>
                        <label class="w-32 ">
                            {move|| format!("{}元", round_dp_str(form.stamp_duty.get(), 3))}
                        </label>
                    </div>
                    <div>
                        <label class="mr-2 label">过户费</label>
                        <label class="w-32 ">
                            {move|| format!("{}元", round_dp_str(form.transfer_fee.get(), 3))}
                        </label>
                    </div>
                    <div>
                        <label class="mr-2 label">其它费用</label>
                        <label class="w-32 ">
                            {move|| format!("{}元", round_dp_str(form.other_fee.get(), 3))}
                        </label>
                    </div>
                    </div>

            </fieldset>
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SubtractReferFormData {
    pub layer: RwSignal<String>,
    pub layer_stock: RwSignal<String>,
    pub layer_price: RwSignal<Decimal>,
    pub commission: RwSignal<Decimal>,
    pub stamp_duty: RwSignal<Decimal>,
    pub transfer_fee: RwSignal<Decimal>,
    pub other_fee: RwSignal<Decimal>,
    pub after_money: RwSignal<Decimal>,
    pub kh: Signal<KhSecuritiesListItem>,
}
impl SubtractReferFormData {
    fn new(stock: StockListItem, kh: KhSecuritiesListItem) -> Self {
        let layer = RwSignal::new("0".to_string());
        let layer_stock = RwSignal::new("0".to_string());
        let layer_price = RwSignal::new(stock.cost);
        let commission = RwSignal::new(Decimal::ZERO);
        let stamp_duty = RwSignal::new(Decimal::ZERO);
        let transfer_fee = RwSignal::new(Decimal::ZERO);
        let other_fee = RwSignal::new(Decimal::ZERO);
        let after_money = RwSignal::new(Decimal::ZERO);
        let kh = Signal::from(kh);
        Self {
            layer,
            layer_stock,
            layer_price,
            commission,
            stamp_duty,
            transfer_fee,
            other_fee,
            after_money,
            kh,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SubtractReferState {
    pub layer: RwSignal<Decimal>,
    pub price: RwSignal<Decimal>,
    pub num: RwSignal<Decimal>,
}
impl SubtractReferState {
    pub fn new() -> Self {
        Self {
            layer: RwSignal::new(Decimal::ZERO),
            price: RwSignal::new(Decimal::ZERO),
            num: RwSignal::new(Decimal::ZERO),
        }
    }
}
