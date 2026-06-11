use crate::models::{GeneratorParams, OptimizeRequest, OptimizeResponse};

fn generator_emission(p: f64, params: &GeneratorParams) -> f64 {
    params.lambda * p * p + params.mu * p + params.nu
}

fn combined_coeffs(params: &GeneratorParams, weight: f64) -> (f64, f64) {
    // Combined quadratic coeff: a = w·ω + (1−w)·λ
    // Combined linear coeff:   b = w·θ + (1−w)·μ
    let a = weight * params.omega + (1.0 - weight) * params.lambda;
    let b = weight * params.theta + (1.0 - weight) * params.mu;
    (a, b)
}

fn combined_const(params: &GeneratorParams, weight: f64) -> f64 {
    // Combined constant term: k = w·υ + (1−w)·ν
    weight * params.upsilon + (1.0 - weight) * params.nu
}

pub fn optimize(req: &OptimizeRequest) -> Result<OptimizeResponse, String> {
    let d = req.demand;
    let dg1 = &req.dg1;
    let dg2 = &req.dg2;
    let w = req.weight.clamp(0.0, 1.0);

    if d <= 0.0 {
        return Err("Demanda deve ser positiva.".into());
    }
    let capacity = dg1.p_max + dg2.p_max;
    if d > capacity {
        return Err(format!(
            "Demanda {:.2} MW excede capacidade máxima {:.2} MW.", d, capacity
        ));
    }

    let (a1, b1) = combined_coeffs(dg1, w);
    let (a2, b2) = combined_coeffs(dg2, w);
    let k1 = combined_const(dg1, w);
    let k2 = combined_const(dg2, w);

    let denominator = 2.0 * (a1 + a2);
    if denominator.abs() < 1e-10 {
        return Err("Parâmetros inválidos: coeficiente combinado ≈ 0.".into());
    }
    let numerator = b2 - b1 + 2.0 * a2 * d;
    let x_unconstrained = numerator / denominator;

    let x_min = f64::max(0.0, d - dg2.p_max);
    let x_max = f64::min(dg1.p_max, d);

    if x_min > x_max + 1e-9 {
        return Err("Não existe alocação viável para esta demanda.".into());
    }
    let x_star = x_unconstrained.clamp(x_min, x_max);
    let y_star = d - x_star;

    let cost_dg1 = dg1.omega * x_star * x_star + dg1.theta * x_star + dg1.upsilon;
    let cost_dg2 = dg2.omega * y_star * y_star + dg2.theta * y_star + dg2.upsilon;
    let emission_dg1 = generator_emission(x_star, dg1);
    let emission_dg2 = generator_emission(y_star, dg2);

    let h11 = 2.0 * a1;
    let h22 = 2.0 * a2;
    let hessian_det = h11 * h22;
    let is_minimum = hessian_det > 0.0 && h11 > 0.0;

    let f_star = a1 * x_star * x_star + b1 * x_star + k1
              + a2 * y_star * y_star + b2 * y_star + k2;

    let weight_pct = (w * 100.0) as u32;
    let obj_desc = if (w - 1.0).abs() < 1e-6 {
        "custo operacional apenas".to_string()
    } else if w.abs() < 1e-6 {
        "emissão de poluentes apenas".to_string()
    } else {
        format!("objetivo combinado (custo {weight_pct}% + emissão {}%)", 100 - weight_pct)
    };

    let explanation = format!(
        "Para atender {:.2} MW otimizando {obj_desc}, resolveu-se ∇L = 0 analiticamente. \
         DG1 → {:.3} MW (custo: ${:.2}, emissão: {:.1} kg) | \
         DG2 → {:.3} MW (custo: ${:.2}, emissão: {:.1} kg). \
         Custo total: ${:.2} · Emissão total: {:.1} kg. \
         det(H) = {:.2} > 0 e H₁₁ = {:.2} > 0 → mínimo global.",
        d, x_star, cost_dg1, emission_dg1, y_star, cost_dg2, emission_dg2,
        cost_dg1 + cost_dg2, emission_dg1 + emission_dg2, hessian_det, h11
    );

    Ok(OptimizeResponse {
        x_star, y_star, cost_dg1, cost_dg2,
        total_cost: cost_dg1 + cost_dg2,
        emission_dg1, emission_dg2,
        total_emission: emission_dg1 + emission_dg2,
        hessian_det, h11, is_minimum, explanation,
        demand: d, weight: w,
        p1_max: dg1.p_max, p2_max: dg2.p_max,
        a1, a2, b1, b2, k1, k2, f_star,
        omega1: dg1.omega, theta1: dg1.theta, upsilon1: dg1.upsilon,
        omega2: dg2.omega, theta2: dg2.theta, upsilon2: dg2.upsilon,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(demand: f64) -> OptimizeRequest {
        OptimizeRequest {
            demand, weight: 1.0,
            dg1: GeneratorParams::dg1_default(),
            dg2: GeneratorParams::dg2_default(),
        }
    }

    #[test]
    fn test_x_star() {
        let r = optimize(&req(5.0)).unwrap();
        assert!((r.x_star - 2.511).abs() < 0.01, "x* errado: {}", r.x_star);
        assert!((r.y_star - 2.489).abs() < 0.01, "y* errado: {}", r.y_star);
    }

    #[test]
    fn test_is_minimum() {
        let r = optimize(&req(5.0)).unwrap();
        assert!(r.is_minimum);
        assert!(r.hessian_det > 0.0);
    }

    #[test]
    fn test_demand_too_high() {
        assert!(optimize(&req(10.0)).is_err());
    }

    #[test]
    fn test_demand_zero() {
        assert!(optimize(&req(0.0)).is_err());
    }

    #[test]
    fn test_sum_equals_demand() {
        let r = optimize(&req(4.0)).unwrap();
        assert!((r.x_star + r.y_star - 4.0).abs() < 1e-9);
    }

    #[test]
    fn test_weight_pure_cost() {
        let r = optimize(&req(5.0)).unwrap();
        assert!((r.x_star - 2.511).abs() < 0.01);
    }

    #[test]
    fn test_weight_pure_emission() {
        let mut req = req(5.0);
        req.weight = 0.0;
        let r = optimize(&req).unwrap();
        assert!(r.emission_dg1 > 0.0);
        assert!(r.emission_dg2 > 0.0);
        assert!(r.total_emission > 0.0);
    }
}
