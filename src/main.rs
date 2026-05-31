use axum::{
    extract::{Json, State},
    routing::{get, post},
    Router,
    response::Html,
};
use serde::{Deserialize, Serialize};

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

// ================= STATE =================

#[derive(Clone)]
struct AppState {
    users: Arc<Mutex<HashMap<String, String>>>, // user -> password simples (demo)
}

// ================= REQUESTS =================

#[derive(Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct SimpleInterestRequest {
    principal: f64,
    rate_percent: f64,
    time_years: f64,
}

#[derive(Deserialize)]
struct CompoundInterestRequest {
    principal: f64,
    rate_percent: f64,
    years: f64,
    compounds_per_year: f64,
}

#[derive(Serialize)]
struct CalcResponse {
    result: f64,
}

// ================= LOGIN =================

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Json<String> {

    let users = state.users.lock().unwrap();

    if let Some(pass) = users.get(&req.username) {
        if pass == &req.password {
            return Json("ok".to_string());
        }
    }

    Json("erro".to_string())
}

// ================= CALCULOS =================

async fn simple_interest(
    Json(req): Json<SimpleInterestRequest>,
) -> Json<CalcResponse> {

    let result =
        req.principal *
        (1.0 + (req.rate_percent / 100.0) * req.time_years);

    Json(CalcResponse { result })
}

async fn compound_interest(
    Json(req): Json<CompoundInterestRequest>,
) -> Json<CalcResponse> {

    let r = req.rate_percent / 100.0;

    let result =
        req.principal *
        (1.0 + r / req.compounds_per_year)
        .powf(req.compounds_per_year * req.years);

    Json(CalcResponse { result })
}

// ================= HTML =================

async fn health() -> Html<&'static str> {
    Html(r#"
<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="UTF-8">
<title>Calculadora Financeira Pro</title>

<script src="https://cdn.jsdelivr.net/npm/chart.js"></script>

<style>
body {
    font-family: Arial;
    background: #0f172a;
    color: white;
    padding: 30px;
}

.container {
    max-width: 900px;
    margin: auto;
}

.card {
    background: rgba(255,255,255,0.08);
    padding: 20px;
    border-radius: 12px;
}

input, button {
    width: 100%;
    padding: 10px;
    margin-top: 5px;
}

button {
    background: #3b82f6;
    color: white;
    border: none;
    cursor: pointer;
}

.resultado {
    margin-top: 10px;
    color: #22c55e;
}
</style>
</head>

<body>

<div class="container">
<div class="card">

<h1>💰 Calculadora Financeira</h1>

<h2>Login</h2>
<input id="user" placeholder="usuário">
<input id="pass" type="password" placeholder="senha">
<button onclick="login()">Entrar</button>
<div id="login_result"></div>

<hr>

<h2>Juros Simples</h2>
<input id="principal" type="number" value="1000">
<input id="rate" type="number" value="10">
<input id="time" type="number" value="1">
<button onclick="calcularSimples()">Calcular</button>
<div id="resultado"></div>

<hr>

<h2>Juros Compostos</h2>
<input id="cp_principal" type="number" value="1000">
<input id="cp_rate" type="number" value="10">
<input id="cp_years" type="number" value="5">
<input id="cp_compounds" type="number" value="12">
<button onclick="calcularComposto()">Calcular</button>
<div id="resultado_composto"></div>

<canvas id="grafico"></canvas>

</div>
</div>

<script>

let grafico = null;

// LOGIN (fake simples)
async function login() {
    const u = document.getElementById('user').value;
    const p = document.getElementById('pass').value;

    if (u === "admin" && p === "admin") {
        document.getElementById('login_result').innerHTML = "Login OK (admin)";
    } else {
        document.getElementById('login_result').innerHTML = "Login inválido";
    }
}

// SIMPLES
async function calcularSimples() {
    const res = await fetch('/simple-interest', {
        method:'POST',
        headers:{'Content-Type':'application/json'},
        body: JSON.stringify({
            principal: Number(document.getElementById('principal').value),
            rate_percent: Number(document.getElementById('rate').value),
            time_years: Number(document.getElementById('time').value)
        })
    });

    const data = await res.json();

    document.getElementById('resultado').innerHTML =
        "R$ " + data.result.toFixed(2);
}

// COMPOSTO + GRAFICO
async function calcularComposto() {

    const p = Number(document.getElementById('cp_principal').value);
    const r = Number(document.getElementById('cp_rate').value);
    const y = Number(document.getElementById('cp_years').value);
    const n = Number(document.getElementById('cp_compounds').value);

    const res = await fetch('/compound-interest', {
        method:'POST',
        headers:{'Content-Type':'application/json'},
        body: JSON.stringify({
            principal: p,
            rate_percent: r,
            years: y,
            compounds_per_year: n
        })
    });

    const data = await res.json();

    document.getElementById('resultado_composto').innerHTML =
        "R$ " + data.result.toFixed(2);

    let labels = [];
    let values = [];

    for (let i = 0; i <= y; i++) {
        values.push(p * Math.pow(1 + (r/100)/n, n*i));
        labels.push("Ano " + i);
    }

    const ctx = document.getElementById('grafico').getContext('2d');

    if (grafico) grafico.destroy();

    grafico = new Chart(ctx, {
        type: 'line',
        data: {
            labels,
            datasets: [{
                label: 'Patrimônio',
                data: values,
                borderWidth: 2
            }]
        }
    });
}

</script>

</body>
</html>
"#)
}

// ================= ROUTES =================

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    let state = AppState {
        users: Arc::new(Mutex::new(HashMap::new())),
    };

    // usuário padrão
    state.users.lock().unwrap().insert("admin".to_string(), "admin".to_string());

    let app = Router::new()
        .route("/", get(health))
        .route("/login", post(login))
        .route("/simple-interest", post(simple_interest))
        .route("/compound-interest", post(compound_interest))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    println!("Running on http://127.0.0.1:3000");

    axum::serve(listener, app).await?;

    Ok(())
}