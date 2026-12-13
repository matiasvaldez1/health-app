use crate::db::DbPool;
use crate::models::*;
use crate::services;
use serde::{Deserialize, Serialize};

const CLAUDE_API_URL: &str = "https://api.anthropic.com/v1/messages";
// Alias form — auto-tracks the current Sonnet 4.6 snapshot so the app keeps
// working when Anthropic retires individual snapshots. Trades exact
// reproducibility for stability. Keep MODEL_DISPLAY in src/routes/settings/+page.svelte
// in sync when bumping the major version here.
const MODEL: &str = "claude-sonnet-4-6";

#[derive(Serialize)]
struct ApiRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<Message>,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ApiResponse {
    content: Vec<ContentBlock>,
}

#[derive(Deserialize)]
struct ContentBlock {
    text: Option<String>,
}

pub struct HealthContext {
    pub recent_weights: Vec<WeightEntry>,
    pub recent_meditations: Vec<MeditationSession>,
    pub recent_feelings: Vec<FeelingEntry>,
}

pub fn gather_context(pool: &DbPool) -> Result<HealthContext, String> {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let thirty_days_ago = (chrono::Local::now() - chrono::Duration::days(30))
        .format("%Y-%m-%d")
        .to_string();
    let seven_days_ago = (chrono::Local::now() - chrono::Duration::days(7))
        .format("%Y-%m-%d")
        .to_string();

    let recent_weights = services::list_weights(pool, Some(thirty_days_ago.clone()), Some(today.clone()))?;
    let recent_meditations = services::list_meditations(pool, Some(thirty_days_ago), Some(today.clone()))?;
    let recent_feelings = services::list_feelings(pool, Some(seven_days_ago), Some(today))?;

    Ok(HealthContext {
        recent_weights,
        recent_meditations,
        recent_feelings,
    })
}

fn build_prompt(ctx: &HealthContext) -> String {
    let mut prompt = String::from(
        "Sos un asistente de salud y bienestar que habla en castellano rioplatense (Argentina). \
        En base a los siguientes datos personales de salud, generá entre 3 y 5 tips personalizados y accionables.\n\n",
    );

    prompt.push_str("## Registros de peso (últimos 30 días)\n");
    if ctx.recent_weights.is_empty() {
        prompt.push_str("Sin registros de peso.\n");
    } else {
        for w in &ctx.recent_weights {
            prompt.push_str(&format!(
                "- {} | {:.1} kg{}\n",
                w.date,
                w.weight_kg,
                w.notes.as_ref().map(|n| format!(" | {}", n)).unwrap_or_default()
            ));
        }
    }

    prompt.push_str("\n## Sesiones de meditación (últimos 30 días)\n");
    if ctx.recent_meditations.is_empty() {
        prompt.push_str("Sin sesiones de meditación.\n");
    } else {
        for m in &ctx.recent_meditations {
            prompt.push_str(&format!(
                "- {} a las {} | {} min{}\n",
                m.date,
                m.time,
                m.duration_min,
                m.notes.as_ref().map(|n| format!(" | {}", n)).unwrap_or_default()
            ));
        }
    }

    prompt.push_str("\n## Estado de ánimo (últimos 7 días)\n");
    if ctx.recent_feelings.is_empty() {
        prompt.push_str("Sin entradas de estado de ánimo.\n");
    } else {
        for f in &ctx.recent_feelings {
            prompt.push_str(&format!(
                "- {} | {}{}\n",
                f.date,
                f.content,
                f.mood_score
                    .map(|s| format!(" (ánimo: {}/10)", s))
                    .unwrap_or_default()
            ));
        }
    }

    prompt.push_str(
        "\nReglas de formato (IMPORTANTES — seguilas al pie de la letra):\n\
        - Respondé enteramente en castellano rioplatense (usá vos, no tú).\n\
        - NO uses sintaxis de markdown: nada de **, ##, *, -, ni emojis decorativos.\n\
        - Devolvé entre 3 y 5 tips.\n\
        - Cada tip se compone de: una primera línea con el título corto (máximo 6 palabras), \
        una línea en blanco, y luego 1 a 3 oraciones de descripción.\n\
        - Separá cada tip del siguiente con una línea que contenga exactamente tres guiones: ---\n\
        - No agregues introducción, conclusión, ni texto fuera de los tips.\n\
        \nContenido:\n\
        - Sé alentador, específico, y referenciá patrones concretos de los datos.\n\
        - Sugerí acciones chicas y realizables.\n\
        - Si hay poca data, animá a registrar más en vez de inventar.\n",
    );

    prompt
}

pub async fn generate_tips(api_key: &str, pool: &DbPool) -> Result<String, String> {
    let ctx = gather_context(pool)?;
    let prompt = build_prompt(&ctx);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;
    let body = ApiRequest {
        model: MODEL.to_string(),
        max_tokens: 1024,
        messages: vec![Message {
            role: "user".to_string(),
            content: prompt,
        }],
    };

    let resp = client
        .post(CLAUDE_API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| {
            eprintln!("Claude request transport error: {}", e);
            if e.is_timeout() {
                "La API de Claude tardó demasiado en responder. Probá de nuevo en un rato.".to_string()
            } else if e.is_connect() {
                "No se pudo conectar con la API de Claude. Revisá tu conexión a internet.".to_string()
            } else {
                "Ocurrió un error al contactar la API de Claude. Probá de nuevo más tarde.".to_string()
            }
        })?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        eprintln!("Claude API non-success {}: {}", status, body);
        let friendly = match status.as_u16() {
            401 | 403 => "Tu clave de Claude no es válida o no tiene permisos. Revisala en Configuración.".to_string(),
            404 => "El modelo de Claude configurado ya no está disponible. Actualizá la app.".to_string(),
            429 => "Llegaste al límite de la API de Claude. Esperá unos minutos antes de volver a intentar.".to_string(),
            400 => "La solicitud a Claude no fue aceptada. Si el problema persiste, avisanos.".to_string(),
            500..=599 => "La API de Claude no está respondiendo bien ahora mismo. Intentá de nuevo en un rato.".to_string(),
            _ => format!("La API de Claude respondió con un error inesperado (status {}). Probá de nuevo más tarde.", status.as_u16()),
        };
        return Err(friendly);
    }

    let api_resp: ApiResponse = resp
        .json()
        .await
        .map_err(|e| {
            eprintln!("Claude response parse error: {}", e);
            "Claude devolvió una respuesta inesperada. Probá de nuevo en un rato.".to_string()
        })?;

    let text = api_resp
        .content
        .into_iter()
        .filter_map(|c| c.text)
        .collect::<Vec<_>>()
        .join("\n");

    Ok(text)
}
