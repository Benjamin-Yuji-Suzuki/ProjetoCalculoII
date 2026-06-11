pub mod components;
pub mod models;
pub mod optimizer;
pub mod server_fns;

use components::{
    input_form::InputForm,
    math_explanation::MathExplanation,
    optimization_graph::OptimizationGraph,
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

            <section class="symbol-glossary glass">
                <details>
                    <summary>"📖 Glossário de Símbolos"</summary>
                    <div class="context-body">
                        <p><strong>"Coeficientes de entrada"</strong></p>
                        <table class="sym-table">
                            <tr><th>Símbolo</th><th>Significado</th><th>Unidade</th></tr>
                            <tr><td><code>ω<sub>i</sub></code></td><td>Coeficiente quadrático de <strong>custo</strong> do gerador i</td><td>"$/MW" <sup>2</sup></td></tr>
                            <tr><td><code>θ<sub>i</sub></code></td><td>Coeficiente linear de <strong>custo</strong> do gerador i</td><td>$/MW</td></tr>
                            <tr><td><code>υ<sub>i</sub></code></td><td>Coeficiente constante de <strong>custo</strong> do gerador i</td><td>$</td></tr>
                            <tr><td><code>λ<sub>i</sub></code></td><td>Coeficiente quadrático de <strong>emissão</strong> do gerador i</td><td>"kg/MW" <sup>2</sup></td></tr>
                            <tr><td><code>μ<sub>i</sub></code></td><td>Coeficiente linear de <strong>emissão</strong> do gerador i</td><td>kg/MW</td></tr>
                            <tr><td><code>ν<sub>i</sub></code></td><td>Coeficiente constante de <strong>emissão</strong> do gerador i</td><td>kg</td></tr>
                            <tr><td><code>Pmax<sub>i</sub></code></td><td>Capacidade máxima do gerador i</td><td>MW</td></tr>
                        </table>
                        <p><strong>"Variáveis do problema"</strong></p>
                        <table class="sym-table">
                            <tr><th>Símbolo</th><th>Significado</th><th>Unidade</th></tr>
                            <tr><td><code>D</code></td><td>Demanda total a ser atendida</td><td>MW</td></tr>
                            <tr><td><code>w</code></td><td>Peso do trade-off (0 = só emissão, 1 = só custo)</td><td>-</td></tr>
                            <tr><td><code>x</code></td><td>Potência alocada ao DG1</td><td>MW</td></tr>
                            <tr><td><code>y</code></td><td>Potência alocada ao DG2</td><td>MW</td></tr>
                        </table>
                        <p><strong>"Funções objetivo (Eq. 11 e 15 do artigo)"</strong></p>
                        <table class="sym-table">
                            <tr><th>Função</th><th>Fórmula</th></tr>
                            <tr><td><code>C(P)</code></td><td><code>ωP<sup>2</sup> + θP + υ</code> (custo, $/h)</td></tr>
                            <tr><td><code>E(P)</code></td><td><code>λP<sup>2</sup> + μP + ν</code> (emissão, kg/h)</td></tr>
                            <tr><td><code>f(x,y)</code></td><td><code>wC(x,y) + (1-w)E(x,y)</code> (combinada)</td></tr>
                        </table>
                        <p><strong>"Resultados"</strong></p>
                        <table class="sym-table">
                            <tr><th>Símbolo</th><th>Significado</th></tr>
                            <tr><td><code>(x*, y*)</code></td><td>Alocação ótima dos geradores (MW)</td></tr>
                            <tr><td><code>det(H)</code></td><td>Determinante da Hessiana (classificação do ponto)</td></tr>
                            <tr><td><code>H<sub>11</sub></code></td><td>Primeiro menor principal da Hessiana</td></tr>
                        </table>
                        <p><strong>"Valores padrão (DG1 vs DG2)"</strong></p>
                        <table class="sym-table">
                            <tr><th>Coef</th><th>DG1</th><th>DG2</th><th>Interpretação</th></tr>
                            <tr><td><code>ω</code></td><td>28.5</td><td>28.8</td><td>DG1 tem custo quadrático menor, vantagem só em altas cargas</td></tr>
                            <tr><td><code>θ</code></td><td>87.8</td><td>87.6</td><td>DG2 tem custo linear menor (mais barato por MW extra em baixa carga)</td></tr>
                            <tr><td><code>υ</code></td><td>127.0</td><td>125.0</td><td>DG2 tem custo fixo 2 dólares menor</td></tr>
                            <tr><td><code>λ</code></td><td>0.85</td><td>0.62</td><td>DG2 emite <strong>27% menos</strong> por MW (diferença significativa)</td></tr>
                            <tr><td><code>μ</code></td><td>3.2</td><td>2.9</td><td>DG2 tem emissão linear menor</td></tr>
                            <tr><td><code>ν</code></td><td>8.0</td><td>6.5</td><td>DG2 tem emissão fixa menor</td></tr>
                            <tr><td><code>Pmax</code></td><td>3.5</td><td>2.5</td><td>DG1 tem 1 MW a mais de capacidade total</td></tr>
                        </table>
                        <p style="margin:0.5rem 0 0;font-size:0.78rem;color:var(--text-muted);line-height:1.6;">
                            "DG2 é mais barato em carga baixa/média (θ e υ menores) e " <strong>"muito"</strong> " menos poluente (λ=0.62 vs 0.85). DG1 só leva vantagem no custo perto da capacidade máxima. O trade-off existe porque não há um gerador que seja simultaneamente o mais barato e o menos poluente em todas as faixas de operação."
                        </p>
                        <p class="glossary-ref">
                            "Artigo: Alzahrani et al., IEEE Access (2023)  |  DOI: 10.1109/ACCESS.2023.3263264"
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
                <OptimizationGraph result=result />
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
