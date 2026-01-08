use tower::common::float_round;

pub fn calcu_target(source: f32, rate: f32) -> f32 {
    float_round(source * (100. + rate) / 100., 3)
}

pub fn calcu_source(target: f32, rate: f32) -> f32 {
    float_round(target * 100. / (100. + rate), 3)
}

pub fn calcu_rate(source: f32, target: f32) -> f32 {
    float_round(target * 100. / source - 100., 2)
}

pub fn calcu_rate_str(source: f32, target: f32) -> String {
    let rate = calcu_rate(source, target);
    format!("{:.2}", rate)
}
pub fn calcu_target_str(source: f32, rate: f32) -> String {
    let refer = calcu_target(source, rate);
    format!("{:.3}", refer)
}

pub fn calcu_source_str(target: f32, rate: f32) -> String {
    let refer = calcu_source(target, rate);
    format!("{:.3}", refer)
}
