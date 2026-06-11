use leptos::either::Either;
use leptos::prelude::*;
use crate::models::OptimizeResponse;

#[component]
pub fn ResultCard(result: ReadSignal<Option<OptimizeResponse>>) -> impl IntoView {
    view! {
        <Show when=move || result.get().is_some()>
            {move || result.get().map(|r| {
                let total = r.x_star + r.y_star;
                let pct1 = if total > 0.0 { (r.x_star / total) * 100.0 } else { 50.0 };
                let pct2 = if total > 0.0 { (r.y_star / total) * 100.0 } else { 50.0 };

                view! {
                    <div class="result-card glass">
                        <h2>
                            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"/>
                                <polyline points="22 4 12 14.01 9 11.01"/>
                            </svg>
                            "Resultado da Otimização"
                        </h2>

                        <div class="allocation-bar">
                            <div class="bar-container">
                                <div class="bar-fill bar-dg1" style=format!("width: {:.1}%", pct1)>
                                    {format!("{:.1}%", pct1)}
                                </div>
                                <div class="bar-fill bar-dg2" style=format!("width: {:.1}%", pct2)>
                                    {format!("{:.1}%", pct2)}
                                </div>
                            </div>
                            <div class="bar-labels">
                                <div class="bar-label">
                                    <div class="bar-label-dot" style="background: var(--dg1-color)"></div>
                                    <span>"DG1: " {format!("{:.3} MW", r.x_star)}</span>
                                </div>
                                <div class="bar-label">
                                    <div class="bar-label-dot" style="background: var(--dg2-color)"></div>
                                    <span>"DG2: " {format!("{:.3} MW", r.y_star)}</span>
                                </div>
                            </div>
                        </div>

                        <div class="result-grid">
                            <div class="result-section">
                                <span class="section-title">"Custo Operacional"</span>
                                <div class="result-item result-dg1">
                                    <span class="label">"DG1"</span>
                                    <span class="value">{format!("${:.2}", r.cost_dg1)}</span>
                                </div>
                                <div class="result-item result-dg2">
                                    <span class="label">"DG2"</span>
                                    <span class="value">{format!("${:.2}", r.cost_dg2)}</span>
                                </div>
                                <div class="result-item highlight">
                                    <span class="label">"Total"</span>
                                    <span class="value">{format!("${:.2}", r.total_cost)}</span>
                                </div>
                            </div>
                            <div class="result-section">
                                <span class="section-title">"Emissão de Poluentes"</span>
                                <div class="result-item result-dg1">
                                    <span class="label">"DG1"</span>
                                    <span class="value">{format!("{:.1} kg", r.emission_dg1)}</span>
                                </div>
                                <div class="result-item result-dg2">
                                    <span class="label">"DG2"</span>
                                    <span class="value">{format!("{:.1} kg", r.emission_dg2)}</span>
                                </div>
                                <div class="result-item highlight">
                                    <span class="label">"Total"</span>
                                    <span class="value">{format!("{:.1} kg", r.total_emission)}</span>
                                </div>
                            </div>
                        </div>

                        <div class="hessian-info">
                            <span>"det(H) = " {format!("{:.2}", r.hessian_det)}</span>
                            <span class="sep">"·"</span>
                            <span>"H₁₁ = " {format!("{:.2}", r.h11)}</span>
                            <span class="sep">"·"</span>
                            {if r.is_minimum {
                                Either::Left(view! {
                                    <span class="tag-success">
                                        <svg xmlns="http://www.w3.org/2000/svg" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                            <polyline points="20 6 9 17 4 12"/>
                                        </svg>
                                        "Mínimo Global"
                                    </span>
                                })
                            } else {
                                Either::Right(view! {
                                    <span>"⚠️ Verificar"</span>
                                })
                            }}
                        </div>
                    </div>
                }
            })}
        </Show>
    }
}
