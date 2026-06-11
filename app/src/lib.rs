pub mod components;
pub mod models;
pub mod optimizer;
pub mod server_fns;

use components::{
    input_form::InputForm,
    math_explanation::MathExplanation,
    result_card::ResultCard,
};
use crate::models::OptimizeResponse;
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::components::Router;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="pt-BR">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <style>{include_str!("../../style/main.css")}</style>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Title text="Smart Grid Energy Optimizer"/>
        <Router>
            <main>
                <HomePage/>
            </main>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let (result, set_result)   = signal::<Option<OptimizeResponse>>(None);
    let (error,  set_error)    = signal::<Option<String>>(None);
    let (loading, set_loading) = signal(false);

    view! {
        <div class="app-container">
            <header class="app-header">
                <h1>
                    <span class="logo-badge">
                        <svg xmlns="http://www.w3.org/2000/svg" width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="color: var(--energy)">
                            <path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z"/>
                        </svg>
                    </span>
                    "Smart Grid Optimizer"
                </h1>
                <p class="subtitle">
                    "Alocação ótima de geradores via otimização multivariável"
                </p>
            </header>

            <section class="problem-context glass">
                <details>
                    <summary>"📋 Contexto do Problema (artigo de referência)"</summary>
                    <div class="context-body">
                        <p>
                            <strong>"Problema:"</strong>
                            " Um "
                            <em>Distribution System Operator (DSO)</em>
                            " precisa atender a demanda de consumidores residenciais, comerciais e industriais utilizando "
                            <strong>"geradores a diesel (DGs)"</strong>
                            ", baterias (BESS), fontes renováveis (solar, eólica) e a rede elétrica. O objetivo é "
                            <strong>"minimizar simultaneamente"</strong>
                            " o custo operacional (OB1), a emissão de poluentes (OB2) e a perda de carga (LOLE — OB3)."
                        </p>
                        <p>
                            <strong>"Simplificação adotada:"</strong>
                            " Este sistema modela o subproblema de "
                            <strong>"despacho econômico-ambiental de 2 DGs"</strong>
                            " com funções de custo e emissão quadráticas (Eq. 11 e Eq. 15 do artigo). A otimização multi-objetivo é convertida em objetivo único via "
                            <strong>"soma ponderada"</strong>
                            ", mantendo a restrição de balanço P₁ + P₂ = D. Resolve-se analiticamente pelo método dos "
                            <strong>"multiplicadores de Lagrange"</strong>
                            " (∇L = 0) e classifica-se o ponto crítico pela "
                            <strong>"matriz Hessiana"</strong>
                            "."
                        </p>
                        <p>
                            <strong>"Persona:"</strong>
                            " Carlos Mendonça, engenheiro de operações do DSO. Precisa decidir quanto cada gerador deve produzir a cada hora para minimizar custo e emissão, sem conhecimento matemático avançado."
                        </p>
                    </div>
                </details>
            </section>

            <section class="content">
                <InputForm
                    set_result=set_result
                    set_error=set_error
                    set_loading=set_loading
                />

                <Show when=move || loading.get()>
                    <div class="loading glass">
                        <div class="spinner" aria-hidden="true"></div>
                        <span>"Calculando ponto ótimo..."</span>
                    </div>
                </Show>

                <Show when=move || error.get().is_some()>
                    <div class="error-box glass" role="alert">
                        <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" style="flex-shrink:0;margin-top:1px">
                            <circle cx="12" cy="12" r="10"/>
                            <line x1="12" y1="8" x2="12" y2="12"/>
                            <line x1="12" y1="16" x2="12.01" y2="16"/>
                        </svg>
                        <span>{move || error.get().unwrap_or_default()}</span>
                    </div>
                </Show>

                <ResultCard result=result />
                <MathExplanation result=result />
            </section>

            <footer>
                <p>
                    "Alzahrani et al., "
                    <em>"IEEE Access"</em>
                    " (2023) · DOI: 10.1109/ACCESS.2023.3263264"
                </p>
            </footer>
        </div>
    }
}
