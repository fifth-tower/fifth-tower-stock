use leptos::prelude::*;
use leptos_icons::Icon;

use crate::page::util::{calcu_source_str, calcu_target_str};

#[component]
pub(crate) fn Refer(value: RwSignal<String>, refer_type: ReferType) -> impl IntoView {
    view! {
        <fieldset class="p-4 border fieldset bg-base-300 border-base-300 rounded-box w-xs">
            <legend class="fieldset-legend">{refer_type.legend()}</legend>
            <div class="flex gap-4">
                <ul class="timeline timeline-vertical">
                    {move || {
                        (0..5)
                            .map(|rate| {
                                view! { <ReferItem rate value refer_type /> }
                            })
                            .collect_view()
                    }}
                </ul>
                <ul class="timeline timeline-vertical">
                    {move || {
                        (5..10)
                            .map(|rate| {
                                view! { <ReferItem rate value refer_type /> }
                            })
                            .collect_view()
                    }}
                </ul>
            </div>
        </fieldset>
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ReferType {
    Buy,
    Sale,
}
impl ReferType {
    fn legend(&self) -> String {
        match self {
            Self::Buy => "买入参考",
            Self::Sale => "卖出参考",
        }
        .into()
    }
}

#[component]
fn ReferItem(rate: i32, value: RwSignal<String>, refer_type: ReferType) -> impl IntoView {
    view! {
        <ReferLi rate=rate as f32 + 0.5 value refer_type />
        <ReferLi rate=rate as f32 + 1. value refer_type />
    }
}

#[component]
fn ReferLi(rate: f32, value: RwSignal<String>, refer_type: ReferType) -> impl IntoView {
    view! {
        <li>
            <div class="timeline-start">{rate}%</div>
            <div class="timeline-middle">
                <Icon icon=icondata::AiDollarOutlined />
            </div>
            <div class="timeline-end timeline-box">
                {move || {
                    let value: f32 = value.get().parse().unwrap_or_default();
                    match refer_type {
                        ReferType::Buy => calcu_source_str(value, rate),
                        ReferType::Sale => calcu_target_str(value, rate),
                    }
                }}
            </div>
            <hr />
        </li>
    }
}
