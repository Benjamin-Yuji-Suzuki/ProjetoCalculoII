use leptos::prelude::*;
use crate::models::OptimizeResponse;

#[component]
pub fn MathExplanation(result: ReadSignal<Option<OptimizeResponse>>) -> impl IntoView {
    view! {
        <Show when=move || result.get().is_some()>
            {move || result.get().map(|r| {
                let x = r.x_star;
                let y = r.y_star;
                view! {
                <div class="math-explanation glass">
                    <h3>
                        <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="color: var(--text-muted)">
                            <path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20"/>
                            <path d="M8 11h8"/>
                            <path d="M8 7h6"/>
                        </svg>
                        "Como a solução foi obtida"
                    </h3>

                    <p class="explanation-text">{r.explanation}</p>

                    <div class="calc-preview">
                        <div class="calc-line">
                            <span class="calc-formula">{format!("C₁({:.3}) = {}×{}² + {}×{} + {}", x, r.omega1, x, r.theta1, x, r.upsilon1)}</span>
                        </div>
                        <div class="calc-line calc-indent">
                            <span class="calc-formula">{format!("= {:.3} + {:.3} + {}", r.omega1 * x * x, r.theta1 * x, r.upsilon1)}</span>
                        </div>
                        <div class="calc-line calc-indent">
                            <span class="calc-result">{format!("= ${:.2}/h", r.cost_dg1)}</span>
                            <span class="calc-label">custo DG1</span>
                        </div>
                        <div class="calc-line">
                            <span class="calc-formula">{format!("C₂({:.3}) = {}×{}² + {}×{} + {}", y, r.omega2, y, r.theta2, y, r.upsilon2)}</span>
                        </div>
                        <div class="calc-line calc-indent">
                            <span class="calc-result">{format!("= ${:.2}/h", r.cost_dg2)}</span>
                            <span class="calc-label">custo DG2</span>
                        </div>
                        <div class="calc-divider"></div>
                        <div class="calc-line">
                            <span class="calc-result calc-total">{format!("= ${:.2}/h", r.total_cost)}</span>
                            <span class="calc-label">custo total</span>
                        </div>
                    </div>

                    <details>
                        <summary>"Ver desenvolvimento matemático completo"</summary>
                        <div class="math-steps">

                            <p>"1. Funções de custo (artigo, Eq. 11):"</p>
                            <code>"C₁(x) = ω₁·x² + θ₁·x + υ₁"</code>
                            <code>"C₂(y) = ω₂·y² + θ₂·y + υ₂"</code>

                            <p>"2. Funções de emissão (artigo, Eq. 15):"</p>
                            <code>"E₁(x) = λ₁·x² + μ₁·x + ν₁"</code>
                            <code>"E₂(y) = λ₂·y² + μ₂·y + ν₂"</code>

                            <p>"3. Função combinada (soma ponderada):"</p>
                            <code>"f(x,y) = w·(C₁+C₂) + (1−w)·(E₁+E₂)"</code>
                            <code>{format!("        = {:.0}% custo + {:.0}% emissão", r.weight * 100.0, (1.0 - r.weight) * 100.0)}</code>

                            <p>"4. Restrição de balanço:"</p>
                            <code>"x + y = D"</code>
                            <code>{format!("x + y = {:.2}", r.demand)}</code>

                            <p>"5. Lagrangeano ∇L = 0 → ponto crítico:"</p>
                            <code>"x* = (b₂−b₁+2·a₂·D) / (2·(a₁+a₂))"</code>
                            <code>{format!("   = {:.3} MW", x)}</code>
                            <code>{format!("y* = D − x* = {:.2} − {:.3} = {:.3} MW", r.demand, x, y)}</code>

                            <p>"6. Cálculo dos custos no ponto ótimo:"</p>
                            <code>{format!("C₁(x*) = {:.1} × {:.3}² + {:.1} × {:.3} + {:.1}", r.omega1, x, r.theta1, x, r.upsilon1)}</code>
                            <code>{format!("       = {:.1} × {:.3} + {:.3} + {:.1}", r.omega1, x * x, r.theta1 * x, r.upsilon1)}</code>
                            <code>{format!("       = {:.3} + {:.3} + {:.1}", r.omega1 * x * x, r.theta1 * x, r.upsilon1)}</code>
                            <code>{format!("       = ${:.2}/h", r.cost_dg1)}</code>
                            <code>{format!("C₂(y*) = {:.1} × {:.3}² + {:.1} × {:.3} + {:.1}", r.omega2, y, r.theta2, y, r.upsilon2)}</code>
                            <code>{format!("       = ${:.2}/h", r.cost_dg2)}</code>
                            <code>{format!("Custo total = ${:.2}/h", r.total_cost)}</code>

                            <p>"7. Cálculo das emissões no ponto ótimo:"</p>
                            <code>{format!("E₁(x*) = {:.2} kg/h", r.emission_dg1)}</code>
                            <code>{format!("E₂(y*) = {:.2} kg/h", r.emission_dg2)}</code>
                            <code>{format!("Emissão total = {:.1} kg/h", r.total_emission)}</code>

                            <p>"8. Classificação pela Hessiana:"</p>
                            <code>{format!("H = [[2a₁, 0], [0, 2a₂]] = [[{:.2}, 0], [0, {:.2}]]", r.h11, r.h11 * r.a2 / r.a1)}</code>
                            <code>{format!("det(H) = {:.2} > 0", r.hessian_det)}</code>
                            <code>{format!("H₁₁ = {:.2} > 0", r.h11)}</code>
                            <code>"→ MATRIZ POSITIVA DEFINIDA → PONTO DE MÍNIMO GLOBAL"</code>

                            <p style="margin-top:1rem;font-size:0.75rem;color:var(--text-dim);font-weight:400;">
                                "Os coeficientes ω, θ, υ (custo) e λ, μ, ν (emissão) são extraídos do artigo IEEE Access (2023), baseados em curvas de desempenho reais de geradores a diesel."
                            </p>
                        </div>
                    </details>
                </div>
            }})}
        </Show>
    }
}