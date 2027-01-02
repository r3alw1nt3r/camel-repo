use std::time::Duration;

// tiny http helpers, so nothing shells out to curl (android has none anyway).
// background threads only. never the render loop.

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .new_agent()
}

pub fn http_get_text(url: &str, timeout_secs: u64) -> Result<String, String> {
    let agent = agent(Duration::from_secs(timeout_secs.max(1)));
    let mut resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("get {url}: {e}"))?;
    resp.body_mut()
        .read_to_string()
        .map_err(|e| format!("read {url}: {e}"))
}

pub fn http_head_content_length(url: &str, timeout_secs: u64) -> Option<u64> {
    let agent = agent(Duration::from_secs(timeout_secs.max(1)));
    let resp = agent.head(url).call().ok()?;
    resp.headers()
        .get("content-length")?
        .to_str()
        .ok()?
        .trim()
        .parse()
        .ok()
}

#[derive(Clone, Debug)]
pub struct JsonResponse {
    pub status: u16,
    pub body: String,
}

// for the sync client: any http status is data, only transport failure is Err
pub fn http_request(
    method: &str,
    url: &str,
    bearer: Option<&str>,
    json_body: Option<&serde_json::Value>,
    timeout_secs: u64,
) -> Result<JsonResponse, String> {
    let agent = agent(Duration::from_secs(timeout_secs.max(1)));
    // ureq types GET/DELETE builders as bodyless and POST/PUT as with-body,
    // so the two families are built separately instead of unified
    let resp = match method {
        "GET" | "DELETE" => {
            let mut req = if method == "GET" {
                agent.get(url)
            } else {
                agent.delete(url)
            };
            if let Some(token) = bearer {
                req = req.header("Authorization", format!("Bearer {token}"));
            }
            req.call()
        }
        "POST" | "PUT" => {
            let mut req = if method == "POST" {
                agent.post(url)
            } else {
                agent.put(url)
            };
            if let Some(token) = bearer {
                req = req.header("Authorization", format!("Bearer {token}"));
            }
            match json_body {
                Some(body) => req.send_json(body.clone()),
                None => req.send_empty(),
            }
        }
        other => return Err(format!("unsupported method {other}")),
    };
    match resp {
        Ok(mut r) => {
            let status = r.status().as_u16();
            let body = r.body_mut().read_to_string().unwrap_or_default();
            Ok(JsonResponse { status, body })
        }
        Err(ureq::Error::StatusCode(code)) => Ok(JsonResponse {
            status: code,
            body: String::new(),
        }),
        Err(e) => Err(format!("{method} {url}: {e}")),
    }
}
