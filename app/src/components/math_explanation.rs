use leptos::prelude::*;
use crate::models::OptimizeResponse;

#[component]
pub fn MathExplanation(result: ReadSignal<Option<OptimizeResponse>>) -> impl IntoView {
    view! {
        <Show when=move || result.get().is_some()>
            {move || result.get().map(|r| view! {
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

                    <details>
                        <summary>"Ver desenvolvimento matemático completo"</summary>
                        <div class="math-steps">
                            <p>"OB1 — Custo operacional (Eq. 10–13 do artigo):"</p>
                            <code>"C₁(x) = ω₁x² + θ₁x + ϑ₁"</code>
                            <code>"C₂(y) = ω₂y² + θ₂y + ϑ₂"</code>

                            <p>"OB2 — Emissão de poluentes (Eq. 14–16 do artigo):"</p>
                            <code>"E₁(x) = λ₁x² + μ₁x + ν₁"</code>
                            <code>"E₂(y) = λ₂y² + μ₂y + ν₂"</code>

                            <p>"Função objetivo combinada (soma ponderada):"</p>
                            <code>"f(x,y) = w·(C₁+C₂) + (1−w)·(E₁+E₂)"</code>

                            <p>"Restrição de balanço:"</p>
                            <code>"x + y = D  →  y = D − x"</code>

                            <p>"Substituindo y = D−x, fica g(x) = a·x² + b·x + constante, onde:"</p>
                            <code>"a = w·(ω₁+ω₂) + (1−w)·(λ₁+λ₂)"</code>
                            <code>"b = w·(θ₁−θ₂−2ω₂D) + (1−w)·(μ₁−μ₂−2λ₂D)"</code>

                            <p>"Gradiente igualado a zero (∇g = 0):"</p>
                            <code>"g′(x) = 2·a·x + b = 0"</code>

                            <p>"Ponto crítico:"</p>
                            <code>"x* = (θ₂−θ₁+2ω₂D) / (2(ω₁+ω₂))"</code>
                            <code>""(para w=1, custo puro)""</code>

                            <p>"Classificação pela Hessiana:"</p>
                            <code>"H = diag(2a₁, 2a₂) → det(H) = 4·a₁·a₂ > 0, H₁₁ > 0 → MÍNIMO"</code>
                        </div>
                    </details>
                </div>
            })}
        </Show>
    }
}
