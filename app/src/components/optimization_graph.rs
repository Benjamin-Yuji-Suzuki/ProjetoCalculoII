use leptos::prelude::*;
use crate::models::OptimizeResponse;

const SVG_W: f64 = 500.0;
const SVG_H: f64 = 450.0;
const PAD: f64 = 55.0;
const SEG: usize = 80;

struct Scale {
    ox: f64, oy: f64,
    sx: f64, sy: f64,
}

impl Scale {
    fn new(x_min: f64, x_max: f64, y_min: f64, y_max: f64) -> Self {
        let xr = x_max - x_min;
        let yr = y_max - y_min;
        let sx = if xr > 0.0 { (SVG_W - 2.0 * PAD) / xr } else { 1.0 };
        let sy = if yr > 0.0 { (SVG_H - 2.0 * PAD) / yr } else { 1.0 };
        Self { ox: x_min, oy: y_min, sx, sy }
    }
    fn x(&self, dx: f64) -> f64 { PAD + (dx - self.ox) * self.sx }
    fn y(&self, dy: f64) -> f64 { SVG_H - PAD - (dy - self.oy) * self.sy }
    fn rx(&self, dr: f64) -> f64 { dr * self.sx }
    fn ry(&self, dr: f64) -> f64 { dr * self.sy }
}

fn nice_ticks(max_val: f64) -> Vec<f64> {
    let raw = max_val / 5.0;
    let mag = 10.0f64.powf(raw.log10().floor());
    let residual = raw / mag;
    let step = if residual < 1.5 { 1.0 } else if residual < 3.5 { 2.0 } else if residual < 7.5 { 5.0 } else { 10.0 } * mag;
    let mut ticks = Vec::new();
    let mut t = 0.0;
    while t <= max_val + 1e-9 {
        ticks.push(t);
        t += step;
    }
    ticks
}

fn ellipse_path(cx: f64, cy: f64, rx: f64, ry: f64, sc: &Scale) -> String {
    let mut path = String::new();
    for i in 0..SEG {
        let t = 2.0 * std::f64::consts::PI * (i as f64) / (SEG as f64);
        let dx = cx + rx * t.cos();
        let dy = cy + ry * t.sin();
        let (sx, sy) = (sc.x(dx), sc.y(dy));
        if i == 0 { path.push_str(&format!("M{:.1} {:.1}", sx, sy)); }
        else { path.push_str(&format!(" L{:.1} {:.1}", sx, sy)); }
    }
    path.push_str(" Z");
    path
}

fn format_tick(v: f64) -> String {
    if v.fract().abs() < 1e-6 { format!("{}", v as i64) }
    else { format!("{:.1}", v) }
}

#[component]
pub fn OptimizationGraph(result: ReadSignal<Option<OptimizeResponse>>) -> impl IntoView {
    view! {
        <Show when=move || result.get().is_some()>
            {move || result.get().map(|r| {
                let d = r.demand;
                let x_max = (r.p1_max.max(d) * 1.15).max(0.5);
                let y_max = (r.p2_max.max(d) * 1.15).max(0.5);
                let sc = Scale::new(0.0, x_max, 0.0, y_max);

                let xticks = nice_ticks(x_max);
                let yticks = nice_ticks(y_max);

                let xc = -r.b1 / (2.0 * r.a1);
                let yc = -r.b2 / (2.0 * r.a2);
                let fc = r.a1 * xc * xc + r.b1 * xc + r.k1
                       + r.a2 * yc * yc + r.b2 * yc + r.k2;
                let range = (r.f_star - fc).max(1e-6);

                let factors: [f64; 5] = [0.0, 0.4, 0.7, 1.0, 1.4];
                let mut ellipses = Vec::new();
                for &f in &factors {
                    let level = fc + f * range;
                    let delta = level - fc;
                    if delta <= 0.0 { continue; }
                    let rx = (delta / r.a1).sqrt();
                    let ry = (delta / r.a2).sqrt();
                    if rx.is_finite() && ry.is_finite() && rx > 0.001 && ry > 0.001 {
                        ellipses.push((rx, ry, f));
                    }
                }

                let cx_star = sc.x(r.x_star);
                let cy_star = sc.y(r.y_star);

                view! {
                    <div class="graph-card glass">
                        <h2>
                            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <polyline points="22 12 18 12 15 21 9 3 6 12 2 12"/>
                            </svg>
                            "Visualização da Otimização"
                        </h2>
                        <svg viewBox=format!("0 0 {} {}", SVG_W, SVG_H) style="width:100%;height:auto;display:block" role="img" aria-label="Gráfico de contorno da função objetivo combinada">
                            <defs>
                                <clipPath id="plot-area">
                                    <rect x=PAD y=PAD width=SVG_W - 2.0 * PAD height=SVG_H - 2.0 * PAD />
                                </clipPath>
                            </defs>

                            <rect x="0" y="0" width=SVG_W height=SVG_H fill="transparent" />

                            {xticks.into_iter().map(|t| {
                                let sx = sc.x(t);
                                view! {
                                    <line x1=sx y1=PAD x2=sx y2=SVG_H - PAD stroke="rgba(196,169,154,0.08)" stroke-width="1" />
                                    <text x=sx y=SVG_H - PAD + 16.0 fill="var(--text-dim, #8A7060)" font-size="11" text-anchor="middle" font-family="var(--font, sans-serif)">
                                        {format_tick(t)}
                                    </text>
                                }
                            }).collect::<Vec<_>>()}

                            {yticks.into_iter().map(|t| {
                                let sy = sc.y(t);
                                view! {
                                    <line x1=PAD y1=sy x2=SVG_W - PAD y2=sy stroke="rgba(196,169,154,0.08)" stroke-width="1" />
                                    <text x=PAD - 8.0 y=sy + 4.0 fill="var(--text-dim, #8A7060)" font-size="11" text-anchor="end" font-family="var(--font, sans-serif)">
                                        {format_tick(t)}
                                    </text>
                                }
                            }).collect::<Vec<_>>()}

                            <line x1=PAD y1=PAD x2=PAD y2=SVG_H - PAD stroke="var(--text-dim, #8A7060)" stroke-width="1.5" />
                            <line x1=PAD y1=SVG_H - PAD x2=SVG_W - PAD y2=SVG_H - PAD stroke="var(--text-dim, #8A7060)" stroke-width="1.5" />

                            <text x=SVG_W / 2.0 y=SVG_H - 4.0 fill="var(--text-muted, #C4A99A)" font-size="12" text-anchor="middle" font-family="var(--font, sans-serif)">
                                "DG1 — Potência (MW)"
                            </text>
                            <text transform=format!("rotate(-90, 14, {})", SVG_H / 2.0) x="14" y=SVG_H / 2.0 fill="var(--text-muted, #C4A99A)" font-size="12" text-anchor="middle" font-family="var(--font, sans-serif)">
                                "DG2 — Potência (MW)"
                            </text>

                            <rect x=sc.x(0.0) y=sc.y(r.p2_max) width=sc.rx(r.p1_max) height=sc.ry(r.p2_max) fill="rgba(224,95,42,0.04)" stroke="rgba(224,95,42,0.2)" stroke-width="1" stroke-dasharray="4,3" />

                            {{
                                let x0 = sc.x(0.0);
                                let y0 = sc.y(d);
                                let x1 = sc.x(d);
                                let y1 = sc.y(0.0);
                                let label_x = x0 + 6.0;
                                let label_y = y0 - 8.0;
                                view! {
                                    <line x1=x0 y1=y0 x2=x1 y2=y1 stroke="var(--energy, #F59E0B)" stroke-width="2" stroke-dasharray="6,3" opacity="0.8" />
                                    <text x=label_x y=label_y fill="var(--energy, #F59E0B)" font-size="10" font-family="var(--font, sans-serif)" opacity="0.7">
                                        {format!("x + y = {:.2}", d)}
                                    </text>
                                }
                            }}

                            <g clip-path="url(#plot-area)">
                                {ellipses.into_iter().map(|(rx, ry, f)| {
                                    let alpha = 0.15 + 0.15 * f;
                                    let path_str = ellipse_path(xc, yc, rx, ry, &sc);
                                    view! {
                                        <path d=path_str fill="none" stroke=format!("rgba(224,95,42,{:.2})", alpha) stroke-width="1.5" opacity="0.7" />
                                    }
                                }).collect::<Vec<_>>()}
                            </g>

                            <circle cx=cx_star cy=cy_star r="6" fill="var(--success, #F59E0B)" stroke="#fff" stroke-width="2" opacity="0.95" />
                            <circle cx=cx_star cy=cy_star r="10" fill="none" stroke="var(--success, #F59E0B)" stroke-width="1.5" opacity="0.4" />

                            <line x1=cx_star + 6.0 y1=cy_star - 6.0 x2=cx_star + 10.0 y2=cy_star - 15.0 stroke="var(--success, #F59E0B)" stroke-width="1" opacity="0.4" />
                            <text x=cx_star + 12.0 y=cy_star - 12.0 fill="var(--success, #F59E0B)" font-size="11" font-weight="600" font-family="var(--font, sans-serif)">
                                {format!("({:.2}, {:.2})", r.x_star, r.y_star)}
                            </text>

                            <g transform=format!("translate({}, 12)", SVG_W - 120.0 - PAD)>
                                <rect x="0" y="0" width="120" height="80" rx="4" fill="rgba(15,23,42,0.6)" stroke="var(--border, rgba(86,60,45,0.6))" stroke-width="1" />
                                <text x="8" y="18" fill="var(--text-dim, #8A7060)" font-size="9" font-weight="600" font-family="var(--font, sans-serif)">"Legenda"</text>
                                <line x1="8" y1="32" x2="24" y2="32" stroke="var(--energy, #F59E0B)" stroke-width="2" stroke-dasharray="4,2" opacity="0.8" />
                                <text x="28" y="36" fill="var(--text-muted, #C4A99A)" font-size="9" font-family="var(--font, sans-serif)">"Restrição x + y = D"</text>
                                <circle cx="12" cy="50" r="3" fill="var(--success, #F59E0B)" />
                                <text x="28" y="54" fill="var(--text-muted, #C4A99A)" font-size="9" font-family="var(--font, sans-serif)">"Ponto ótimo (x*, y*)"</text>
                                <rect x="8" y="62" width="16" height="3" rx="1.5" fill="rgba(224,95,42,0.4)" />
                                <text x="28" y="72" fill="var(--text-muted, #C4A99A)" font-size="9" font-family="var(--font, sans-serif)">"Curvas de nível f(x,y)=k"</text>
                            </g>
                        </svg>
                    </div>
                }
            })}
        </Show>
    }
}
