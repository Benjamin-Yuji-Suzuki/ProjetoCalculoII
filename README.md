# Smart Grid Energy Optimizer ⚡

Otimização multi-objetivo (custo operacional + emissão de poluentes) da alocação de geradores distribuídos em _smart grids_, resolvida analiticamente via cálculo multivariável.

**Disciplina:** Resolução de Problemas Multivariáveis — Projeto PBL

**Equipe:**
- Benjamin Yuji Suzuki
- Lucas Mesquita Coelho
- Felipe de Freitas

---

## 📄 Prospecção do Problema (PBL)

**Referência:**
> Alzahrani, A. et al., _"A Strategy for Multi-Objective Energy Optimization in Smart Grid Considering Renewable Energy and Batteries Energy Storage System"_, IEEE Access, vol. 11, pp. 33872–33895, 2023. DOI: [10.1109/ACCESS.2023.3263264](https://doi.org/10.1109/ACCESS.2023.3263264)

**Recorte do artigo:**
> _"This work aims to optimize operational cost, pollution emission, and LOLE via optimal scheduling of load and DERs. Consequently, optimizing these objectives improves SPG performance in aspects of economics, environment, and reliability."_ (Seção II-E)

**Justificativa:** O artigo modela o custo de geradores a diesel como função quadrática (Eq. 11) e a emissão de poluentes também como função quadrática (Eq. 15), ambas em duas ou mais variáveis — perfeitamente adequado ao conteúdo de funções de várias variáveis, derivadas parciais, gradiente e Hessiana.

---

## 👤 Persona

| Campo | Descrição |
|---|---|
| **Nome** | Carlos Mendonça |
| **Profissão** | Engenheiro de Operações do DSO (Distribution System Operator) |
| **Biografia** | 38 anos, formado em Engenharia Elétrica, trabalha há 12 anos no centro de controle de uma distribuidora de energia. Responsável por decidir o despacho de geradores a cada hora para atender a demanda com segurança e eficiência. |
| **Dor** | Precisa decidir rapidamente quantos MW cada gerador deve produzir, mas o método atual (planilhas + tentativa e erro) é lento, não garante optimalidade e ignora o impacto ambiental. |
| **Métricas de sucesso** | Redução de 15% no custo operacional; redução de 20% na emissão de poluentes; decisão em segundos em vez de horas. |
| **Impacto esperado** | Sistema web que, com poucos cliques, exibe a alocação ótima com justificativa matemática acessível. |

---

## 📐 Modelagem Matemática

### Variáveis de decisão

| Variável | Descrição | Unidade |
|---|---|---|
| x | Potência ativa fornecida pelo DG1 | MW |
| y | Potência ativa fornecida pelo DG2 | MW |

### Função objetivo (multi-objetivo)

**OB1 — Custo operacional** (Eq. 10–13 do artigo):

`C(x, y) = (w1 * x^2 + t1 * x + u1) + (w2 * y^2 + t2 * y + u2)`

onde `w_i` = omega_i, `t_i` = theta_i, `u_i` = upsilon_i.

**OB2 — Emissão de poluentes** (Eq. 14–16 do artigo):

`E(x, y) = (l1 * x^2 + m1 * x + n1) + (l2 * y^2 + m2 * y + n2)`

onde `l_i` = lambda_i, `m_i` = mu_i, `n_i` = nu_i.

**Função combinada (soma ponderada):**

`f(x, y) = w * C(x, y) + (1 - w) * E(x, y)`, com `w` entre 0 e 1.

### Domínio e restrições

- 0 <= x <= P1_max
- 0 <= y <= P2_max
- x + y = D (balanço de potência)
- D > 0

### Coeficientes combinados

A função combinada pode ser reescrita como:

`f(x, y) = (a1 * x^2 + b1 * x) + (a2 * y^2 + b2 * y) + constante`

com:

- `a_i = w * omega_i + (1 - w) * lambda_i`
- `b_i = w * theta_i + (1 - w) * mu_i`

### Derivadas parciais

- `df/dx = 2 * a1 * x + b1`
- `df/dy = 2 * a2 * y + b2`

### Gradiente e ponto crítico (multiplicadores de Lagrange)

Restricao: `g(x, y) = x + y - D = 0`

Lagrangeano: `L(x, y, lambda) = f(x, y) + lambda * (x + y - D)`

Condicao de primeira ordem (gradiente = 0):

```
dL/dx = 2*a1*x + b1 + lambda = 0
dL/dy = 2*a2*y + b2 + lambda = 0
dL/dlambda = x + y - D = 0
```

Solução analítica:

```
x* = (b2 - b1 + 2*a2*D) / (2*(a1 + a2))
y* = D - x*
```

### Classificação pela Hessiana

```
H = | 2*a1    0  |
    |   0   2*a2 |

det(H) = 4 * a1 * a2
H11 = 2 * a1
```

Como `a1 > 0` e `a2 > 0` para geradores reais, temos `det(H) > 0` e `H11 > 0` -> **ponto de mínimo global**.

### Interpretação

O par `(x*, y*)` é a alocação que minimiza o custo e a emissão ponderados pelo fator `w`. Quanto maior `w`, mais prioridade ao custo; quanto menor, mais prioridade ao meio ambiente. A Hessiana positiva definida confirma que a solução é o melhor ponto possível dentro das restrições.

---

## 🏗️ Arquitetura do Sistema

```
ProjetoCalculoII/
├── app/                        # Lógica compartilhada
│   └── src/
│       ├── lib.rs              # Componentes App + HomePage + shell
│       ├── models.rs           # GeneratorParams, OptimizeRequest/Response
│       ├── optimizer.rs        # Núcleo matemático (otimização + Hessiana)
│       ├── server_fns.rs       # Server functions (RPC)
│       └── components/
│           ├── input_form.rs   # Formulário de parâmetros + slider trade-off
│           ├── result_card.rs  # Exibição de resultado (custo + emissão)
│           └── math_explanation.rs  # Explicação matemática detalhada
├── server/                     # Entrypoint Axum SSR
│   └── src/main.rs
├── frontend/                   # Entrypoint WASM (hydrate)
│   └── src/lib.rs
├── style/
│   └── main.css                # Estilo glassmorphism escuro (tema Rust)
├── docs/                       # Artigo científico de referência (PDF)
├── Cargo.toml                  # Workspace + config cargo-leptos
├── Cargo.lock
└── skill/                      # Blueprint de design
```

**Stack:** Rust 🦀 | Leptos 0.8 (SSR + hydrate) | Axum 0.8 | WASM

---

## 📋 Requisitos

### Funcionais

| ID | Descrição |
|---|---|
| RF01 | Usuário insere demanda total D (MW) |
| RF02 | Usuário ajusta coeficientes de custo (omega, theta, upsilon) de cada DG |
| RF03 | Usuário ajusta coeficientes de emissão (lambda, mu, nu) de cada DG |
| RF04 | Usuário ajusta trade-off Custo vs Emissao via slider |
| RF05 | Sistema calcula alocacao otima x*, y* |
| RF06 | Sistema exibe custo e emissao individuais e totais |
| RF07 | Sistema exibe classificacao do ponto (minimo global via Hessiana) |
| RF08 | Sistema exibe explicacao matematica detalhada e acessivel |
| RF09 | Sistema valida restricoes (demanda <= capacidade total, limites individuais) |

### Nao funcionais

| ID | Descricao |
|---|---|
| RNF01 | Interface responsiva (mobile + desktop) |
| RNF02 | Design escuro com glassmorphism (tema Rust) |
| RNF03 | Calculo em tempo real (< 1s) |
| RNF04 | Testes unitarios do nucleo matematico |
| RNF05 | Compilacao para WASM (frontend) e nativo (servidor) |

---

## 🚀 Como Rodar

### Pré-requisitos

```bash
# Rust nightly (Leptos 0.8 exige nightly)
rustup toolchain install nightly --allow-downgrade
rustup default nightly

# Target WASM
rustup target add wasm32-unknown-unknown

# cargo-leptos
cargo install cargo-leptos --locked
```

### Desenvolvimento (live reload)

```bash
cargo leptos watch
# Acessar: http://localhost:3000
```

### Testes

```bash
cargo test -p app
```

### Build de produção

```bash
cargo leptos build --release
```

---

## 🎮 Exemplo de Uso

1. Abra http://localhost:3000
2. Insira a demanda: `5.0 MW`
3. Ajuste o slider **Custo × Meio Ambiente**:
   - **100% Custo** → apenas minimiza custo
   - **100% Meio Ambiente** → apenas minimiza emissão
   - **50% / 50%** → trade-off equilibrado
4. Clique em **Calcular Alocação Ótima**
5. Visualize:
   - Barra de alocação DG1 / DG2
   - Custo operacional de cada DG + total
   - Emissão de poluentes de cada DG + total
   - Hessiana det(H) e classificação **Mínimo Global**
   - Explicação matemática completa

### Parâmetros padrão

Tabela de coeficientes para cada gerador:

| Gerador | omega (custo) | theta (custo) | upsilon (custo) | lambda (emissao) | mu (emissao) | nu (emissao) | Pmax (MW) |
|---|---|---|---|---|---|---|---|
| DG1 | 28,5 | 87,8 | 127,0 | 0,85 | 3,2 | 8,0 | 3,5 |
| DG2 | 28,8 | 87,6 | 125,0 | 0,62 | 2,9 | 6,5 | 2,5 |

---

## 📜 Licença

Projeto acadêmico — MIT.

---

> **Declaração de uso de IA:** Este projeto foi desenvolvido com auxílio de inteligência artificial (OpenCode) para geração de código a partir do blueprint, estruturação dos arquivos, verificação de compilação e organização da documentação. Todo o conteúdo gerado foi revisado e validado pela equipe.
