use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::models::{GeneratorParams, OptimizeRequest, OptimizeResponse};
use crate::server_fns::optimize_action;

macro_rules! field_row {
    ($label:expr, $signal:expr, $set:expr, $step:expr) => {
        view! {
            <div class="field-row">
                <label>{$label}</label>
                <input
                    type="number"
                    step=$step
                    prop:value=move || $signal.get()
                    on:input=move |ev| {
                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                            $set.set(v);
                        }
                    }
                />
            </div>
        }
    };
}

#[component]
pub fn InputForm(
    set_result: WriteSignal<Option<OptimizeResponse>>,
    set_error:  WriteSignal<Option<String>>,
    set_loading: WriteSignal<bool>,
) -> impl IntoView {

    let (demand, set_demand) = signal(5.0f64);
    let (weight, set_weight) = signal(1.0f64);

    // DG1
    let (omega1,    set_omega1)    = signal(28.5f64);
    let (theta1,    set_theta1)    = signal(87.8f64);
    let (upsilon1,  set_upsilon1)  = signal(127.0f64);
    let (lambda1,   set_lambda1)   = signal(0.85f64);
    let (mu1,       set_mu1)       = signal(3.2f64);
    let (nu1,       set_nu1)       = signal(8.0f64);
    let (pmax1,     set_pmax1)     = signal(3.5f64);

    // DG2
    let (omega2,    set_omega2)    = signal(28.8f64);
    let (theta2,    set_theta2)    = signal(87.6f64);
    let (upsilon2,  set_upsilon2)  = signal(125.0f64);
    let (lambda2,   set_lambda2)   = signal(0.62f64);
    let (mu2,       set_mu2)       = signal(2.9f64);
    let (nu2,       set_nu2)       = signal(6.5f64);
    let (pmax2,     set_pmax2)     = signal(2.5f64);

    let on_submit = move |_| {
        let req = OptimizeRequest {
            demand: demand.get(),
            weight: weight.get(),
            dg1: GeneratorParams {
                omega:   omega1.get(),   theta:   theta1.get(),
                upsilon: upsilon1.get(), lambda:  lambda1.get(),
                mu:      mu1.get(),      nu:      nu1.get(),
                p_max:   pmax1.get(),
            },
            dg2: GeneratorParams {
                omega:   omega2.get(),   theta:   theta2.get(),
                upsilon: upsilon2.get(), lambda:  lambda2.get(),
                mu:      mu2.get(),      nu:      nu2.get(),
                p_max:   pmax2.get(),
            },
        };

        set_loading.set(true);
        set_result.set(None);
        set_error.set(None);

        spawn_local(async move {
            match optimize_action(req).await {
                Ok(resp) => { set_result.set(Some(resp)); }
                Err(e)   => { set_error.set(Some(e.to_string())); }
            }
            set_loading.set(false);
        });
    };

    let weight_desc = move || {
        let w = weight.get();
        if (w - 1.0).abs() < 1e-6 { "Apenas Custo".into() }
        else if w.abs() < 1e-6 { "Apenas Emissão".into() }
        else { let c = (w * 100.0).round() as u32; format!("Custo {}% · Emissão {}%", c, 100 - c) }
    };

    view! {
        <div class="input-form glass">
            <h2>
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <circle cx="12" cy="12" r="3"/>
                    <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/>
                </svg>
                "Parâmetros"
            </h2>

            <div class="demand-group">
                <label for="demand-input">"Demanda Total D (MW)"</label>
                <input
                    id="demand-input"
                    type="number" step="0.1" min="0.1" max="6.0"
                    prop:value=move || demand.get()
                    on:input=move |ev| {
                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                            set_demand.set(v);
                        }
                    }
                />
            </div>

            <div class="weight-group glass">
                <label>"Trade-off Custo × Emissão"</label>
                <div class="weight-bar">
                    <span>"Custo"</span>
                    <input
                        type="range" min="0" max="1" step="0.05"
                        prop:value=move || weight.get()
                        on:input=move |ev| {
                            if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                set_weight.set(v);
                            }
                        }
                    />
                    <span>"Meio Ambiente"</span>
                </div>
                <span class="weight-label">{weight_desc}</span>
            </div>

            <div class="gen-grid">
                <div class="gen-card">
                    <div class="gen-card-header">
                        <div class="gen-dot gen-dot-dg1"></div>
                        <span>"DG1"</span>
                    </div>
                    <div class="gen-fields">
                        {field_row!("ω₁", omega1,   set_omega1,   "0.1")}
                        {field_row!("θ₁", theta1,   set_theta1,   "0.1")}
                        {field_row!("ϑ₁", upsilon1, set_upsilon1, "1")}
                        <details>
                            <summary>"Emissão (λ₁, μ₁, ν₁)"</summary>
                            {field_row!("λ₁", lambda1, set_lambda1, "0.01")}
                            {field_row!("μ₁", mu1,     set_mu1,     "0.1")}
                            {field_row!("ν₁", nu1,     set_nu1,     "0.1")}
                        </details>
                        {field_row!("P₁ max", pmax1, set_pmax1, "0.1")}
                    </div>
                </div>

                <div class="gen-card">
                    <div class="gen-card-header">
                        <div class="gen-dot gen-dot-dg2"></div>
                        <span>"DG2"</span>
                    </div>
                    <div class="gen-fields">
                        {field_row!("ω₂", omega2,   set_omega2,   "0.1")}
                        {field_row!("θ₂", theta2,   set_theta2,   "0.1")}
                        {field_row!("ϑ₂", upsilon2, set_upsilon2, "1")}
                        <details>
                            <summary>"Emissão (λ₂, μ₂, ν₂)"</summary>
                            {field_row!("λ₂", lambda2, set_lambda2, "0.01")}
                            {field_row!("μ₂", mu2,     set_mu2,     "0.1")}
                            {field_row!("ν₂", nu2,     set_nu2,     "0.1")}
                        </details>
                        {field_row!("P₂ max", pmax2, set_pmax2, "0.1")}
                    </div>
                </div>
            </div>

            <button class="btn-primary" on:click=on_submit>
                <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z"/>
                </svg>
                "Calcular Alocação Ótima"
            </button>
        </div>
    }
}
