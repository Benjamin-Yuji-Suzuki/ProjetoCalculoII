use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratorParams {
    pub omega: f64,
    pub theta: f64,
    pub upsilon: f64,
    pub lambda: f64,
    pub mu: f64,
    pub nu: f64,
    pub p_max: f64,
}

impl GeneratorParams {
    pub fn dg1_default() -> Self {
        Self { omega: 28.5, theta: 87.8, upsilon: 127.0, lambda: 0.85, mu: 3.2, nu: 8.0, p_max: 3.5 }
    }
    pub fn dg2_default() -> Self {
        Self { omega: 28.8, theta: 87.6, upsilon: 125.0, lambda: 0.62, mu: 2.9, nu: 6.5, p_max: 2.5 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizeRequest {
    pub demand: f64,
    pub weight: f64,
    pub dg1: GeneratorParams,
    pub dg2: GeneratorParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizeResponse {
    pub x_star: f64,
    pub y_star: f64,
    pub cost_dg1: f64,
    pub cost_dg2: f64,
    pub total_cost: f64,
    pub emission_dg1: f64,
    pub emission_dg2: f64,
    pub total_emission: f64,
    pub hessian_det: f64,
    pub h11: f64,
    pub is_minimum: bool,
    pub explanation: String,
    pub demand: f64,
    pub weight: f64,
    pub p1_max: f64,
    pub p2_max: f64,
    pub a1: f64,
    pub a2: f64,
    pub b1: f64,
    pub b2: f64,
    pub k1: f64,
    pub k2: f64,
    pub f_star: f64,
    pub omega1: f64,
    pub theta1: f64,
    pub upsilon1: f64,
    pub omega2: f64,
    pub theta2: f64,
    pub upsilon2: f64,
}
