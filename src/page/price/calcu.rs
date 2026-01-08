use crate::page::util::*;

use super::*;
use leptos::prelude::*;
use tower::common::float_equal;

#[component]
pub(crate) fn CalcuPane() -> impl IntoView {
    let form = CalcuFormData::new();
    view! { <CalcuForm form /> }
}

#[component]
fn CalcuForm(form: CalcuFormData) -> impl IntoView {
    Effect::watch(
        move || form.source.get(),
        move |source, _, _| {
            let rate: f32 = form.rate.get_untracked().parse().unwrap_or_default();
            let target: f32 = form.target.get_untracked().parse().unwrap_or_default();
            let source: f32 = source.parse().unwrap_or_default();
            if float_equal(rate, 0.) || float_equal(source, 0.) {
                return;
            }
            let t = calcu_target(source, rate);
            if float_equal(t, target) {
                return;
            }
            form.target.set(calcu_target_str(source, rate))
        },
        false,
    );
    Effect::watch(
        move || form.target.get(),
        move |target, _, _| {
            let rate: f32 = form.rate.get_untracked().parse().unwrap_or_default();
            let source: f32 = form.source.get_untracked().parse().unwrap_or_default();
            let target: f32 = target.parse().unwrap_or_default();
            if float_equal(rate, 0.) || float_equal(target, 0.) {
                return;
            }
            let t = calcu_source(target, rate);
            if float_equal(t, source) {
                return;
            }
            form.source.set(calcu_source_str(target, rate))
        },
        false,
    );
    Effect::watch(
        move || form.rate.get(),
        move |rate, _, _| {
            let source: f32 = form.source.get_untracked().parse().unwrap_or_default();
            let target: f32 = form.target.get_untracked().parse().unwrap_or_default();
            let rate: f32 = rate.parse().unwrap_or_default();
            if float_equal(rate, 0.) {
                return;
            }
            if float_equal(source, 0.) {
                if float_equal(target, 0.) {
                    return;
                }
                form.source.set(calcu_source_str(target, rate))
            }
            if float_equal(source, 0.) {
                return;
            }
            form.target.set(calcu_target_str(source, rate))
        },
        false,
    );
    view! {
        <fieldset class="p-4 border fieldset bg-base-200 border-base-300 rounded-box w-xs">
            <legend class="fieldset-legend">买卖</legend>
            <div class="flex gap-4">
                <div>
                    <label class="mr-2 label">买入价</label>
                    <label class="w-32 input validator">
                        <input
                            type="text"
                            placeholder="请输入"
                            class="grow"
                            pattern="^\\d+(\\.\\d+)?$"
                            title="请输入数字或小数"
                            bind:value=form.source
                        />
                        <kbd class="kbd kbd-sm">元</kbd>
                    </label>
                    <p class="validator-hint">请输入数字或小数</p>
                </div>
                <div>
                    <label class="mr-2 label">收益率</label>
                    <label class="w-24 input validator">
                        <input
                            type="text"
                            placeholder="请输入"
                            class="grow"
                            pattern="^\\d+(\\.\\d+)?$"
                            bind:value=form.rate
                            title="请输入数字或小数"
                        />
                        <kbd class="kbd kbd-sm">%</kbd>
                    </label>
                    <p class="validator-hint">请输入数字或小数</p>
                </div>
                <div>
                    <label class="mr-2 label">卖出价</label>
                    <label class="w-32 input validator">
                        <input
                            type="text"
                            placeholder="请输入"
                            class="grow"
                            pattern="^\\d+(\\.\\d+)?$"
                            title="请输入数字或小数"
                            bind:value=form.target
                        />
                        <kbd class="kbd kbd-sm">元</kbd>
                    </label>
                    <p class="validator-hint">请输入数字或小数</p>
                </div>
            </div>
            <div class="flex gap-4">
                <Refer value=form.source refer_type=ReferType::Sale />
                <Refer value=form.target refer_type=ReferType::Buy />
            </div>
        </fieldset>
    }
}

#[derive(Clone, Copy)]
struct CalcuFormData {
    source: RwSignal<String>,
    rate: RwSignal<String>,
    target: RwSignal<String>,
}
impl CalcuFormData {
    fn new() -> Self {
        let source = RwSignal::new("".to_string());
        let rate = RwSignal::new("".to_string());
        let target = RwSignal::new("".to_string());
        Self {
            source,
            rate,
            target,
        }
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
