use leptos::prelude::*;
use leptos_icons::Icon;
use rust_decimal::{dec, Decimal};
use tower::web::common::WebResultExt;

use crate::service::kh_securities::async_load_kh_by_code;

use super::*;

const CHUNK_SIZE: usize = 10;

///num: 持仓数
#[component]
pub(crate) fn Refer(form: CalcuFormData, num: i64) -> impl IntoView {
    let kh_resource =
        LocalResource::new(move || async_load_kh_by_code(form.stock.get_untracked().kh_code));
    let subtract_state = SubtractReferState::new();
    provide_context(subtract_state);
    let req = form.to_req();

    view! {
        <div class="divider">仓位参考</div>
        <div class="flex gap-4">
            {move || {
                (0..req.layer)
                    .collect::<Vec<i64>>()
                    .chunks(CHUNK_SIZE)
                    .map(|nth| {
                        let nth = nth.to_owned();
                        view! { <ReferItem nth form num /> }
                    })
                    .collect_view()
            }}
        </div>

        {move||{
            kh_resource.to_view(|kh|{
                match kh {
                    Some(kh) => view! {
                                    <div class="divider">减仓参考</div>
                                    <SubtractReferForm stock=form.stock.get_untracked() kh=kh.clone()/>
                                }.into_any(),
                    None => view! {}.into_any(),
                }
            })
        }}
    }
}

#[component]
fn ReferItem(nth: Vec<i64>, form: CalcuFormData, num: i64) -> impl IntoView {
    let subtract_state = expect_context::<SubtractReferState>();
    let req = form.to_req();
    let (num, layer) = (Decimal::from(num), Decimal::from(req.layer));
    let (full_price, empty_price) = (req.full_price, req.empty_price);
    let dec_100 = dec!(100);

    let offset_price = (empty_price - full_price) / layer;
    let offset_rate = offset_price * dec_100 / full_price;
    let offset_total = num / layer;
    let total_rate = empty_price * dec_100 / full_price - dec_100;

    view! {
        <ul class="timeline timeline-vertical">
            {move || {
                nth.iter()
                    .enumerate()
                    .map(|(index, nth)| {
                        let nth = Decimal::from(nth.clone());
                        let total = nth * offset_total;
                        let price = empty_price - nth * offset_price;
                        let rate = total_rate - nth * offset_rate;
                        view! {
                            <ReferLi total price rate first=index == 0  on:click=move|_|{
                                let layer=layer - nth;
                                subtract_state.layer.set(layer);
                                subtract_state.price.set(price);
                                subtract_state.num.set(offset_total);
                            }/>
                            {(nth == layer - dec!(1))
                                .then(|| {
                                    view! {
                                        <ReferLi
                                            total=num
                                            price=full_price
                                            rate=dec!(0)
                                            last=true
                                            on:click=move|_|{
                                                subtract_state.layer.set(Decimal::ZERO);
                                                subtract_state.price.set(full_price);
                                                subtract_state.num.set(offset_total);
                                            }
                                        />
                                    }
                                })}
                        }
                    })
                    .collect_view()
            }}
        </ul>
    }
}
#[component]
fn ReferLi(
    total: Decimal,
    price: Decimal,
    rate: Decimal,
    #[prop(default = false)] first: bool,
    #[prop(default = false)] last: bool,
) -> impl IntoView {
    let round_dp = |n: Decimal, dp: u32| {
        let mut n = n.round_dp(dp);
        n.rescale(dp);
        n.to_string()
    };
    let hr = |show: bool| {
        show.then(|| {
            view! { <hr /> }
        })
    };
    view! {
        <li >
            {hr(!first)} <div class="timeline-start">{round_dp(total, 0)}</div>
            <div class="timeline-middle">
                <Icon icon=icondata::AiDollarOutlined />
            </div> <div class="timeline-end timeline-box">
                <div class="badge badge-ghost badge-sm">{format!("{}%", round_dp(rate, 2))}</div>
                <div class="badge badge-ghost badge-sm text-nowrap">
                    {format!("{}元", round_dp(price, 3))}
                </div>
            </div> {hr(!last)}
        </li>
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_chunks() {
        let layers2 = (0..10).collect::<Vec<i64>>();
        let layers = layers2.chunks(10);
    }
}
