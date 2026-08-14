use serde_json::json;
use std::io::BufRead;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

/// Events flowing from background workers back to the UI thread.
pub enum LlmEvent {
    /// One line of live output (progress, install logs).
    Line(String),
    /// A background operation finished. (ok, message)
    Done(bool, String),
}

/// Quickly check whether an Ollama server answers on the given base URL.
pub fn alive(base: &str) -> bool {
    ureq::get(&format!("{}/api/tags", base))
        .timeout(Duration::from_secs(2))
        .call()
        .is_ok()
}

/// Fetch the list of installed model names.
pub fn fetch_models(base: &str) -> Result<Vec<String>, String> {
    let resp = ureq::get(&format!("{}/api/tags", base))
        .call()
        .map_err(|e| e.to_string())?;
    let v: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(arr) = v.get("models").and_then(|m| m.as_array()) {
        for m in arr {
            if let Some(n) = m.get("name").and_then(|n| n.as_str()) {
                out.push(n.to_string());
            }
        }
    }
    Ok(out)
}

/// Send a chat request to the model. Runs in a background thread so the UI
/// stays responsive while the model thinks.
pub fn chat_async(
    base: &str,
    model: &str,
    system_prompt: &str,
    history: &[(String, String)],
    tx: Sender<LlmEvent>,
) {
    let base = base.to_string();
    let model = model.to_string();
    let system_prompt = system_prompt.to_string();
    let history = history.to_vec();
    thread::spawn(move || {
        let mut msgs: Vec<serde_json::Value> =
            vec![json!({ "role": "system", "content": system_prompt })];
        for (role, content) in &history {
            msgs.push(json!({ "role": role, "content": content }));
        }
        let body = json!({ "model": model, "messages": msgs, "stream": false });
        let result = match ureq::post(&format!("{}/api/chat", base)).send_json(body) {
            Ok(resp) => match resp.into_json::<serde_json::Value>() {
                Ok(v) => v
                    .get("message")
                    .and_then(|m| m.get("content"))
                    .and_then(|c| c.as_str())
                    .map(|s| s.to_string())
                    .ok_or_else(|| "The model returned an empty reply.".to_string()),
                Err(e) => Err(format!("Could not read reply: {}", e)),
            },
            Err(e) => Err(format!("Ollama error: {}", e)),
        };
        let _ = tx.send(match result {
            Ok(text) => LlmEvent::Done(true, text),
            Err(msg) => LlmEvent::Done(false, msg),
        });
    });
}

/// Create a custom model whose system prompt is baked into the Modelfile.
pub fn create_model_async(base: &str, base_model: &str, custom: &str, sys: &str, tx: Sender<LlmEvent>) {
    let base = base.to_string();
    let base_model = base_model.to_string();
    let custom = custom.to_string();
    let sys = sys.to_string();
    thread::spawn(move || {
        let modelfile = format!("FROM {}\nSYSTEM \"\"\"\n{}\n\"\"\"", base_model, sys);
        let body = json!({ "model": custom, "modelfile": modelfile });
        match ureq::post(&format!("{}/api/create", base)).send_json(body) {
            Ok(_) => {
                let _ = tx.send(LlmEvent::Done(
                    true,
                    format!("Created model '{}' with the built-in system prompt.", custom),
                ));
            }
            Err(e) => {
                let _ = tx.send(LlmEvent::Done(false, format!("Create failed: {}", e)));
            }
        }
    });
}

/// Download a small model through the `ollama` CLI, streaming progress lines.
pub fn pull_async(model: &str, tx: Sender<LlmEvent>) {
    let model = model.to_string();
    thread::spawn(move || {
        let mut cmd = match std::process::Command::new("ollama")
            .args(["pull", &model])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                let _ = tx.send(LlmEvent::Done(
                    false,
                    format!("Could not run 'ollama': {}", e),
                ));
                return;
            }
        };
        stream_stdout_stderr(&mut cmd, &tx);
        match cmd.wait() {
            Ok(s) if s.success() => {
                let _ = tx.send(LlmEvent::Done(true, format!("Model '{}' is installed.", model)));
            }
            Ok(s) => {
                let _ = tx.send(LlmEvent::Done(
                    false,
                    format!("'ollama pull' exited with {}", s),
                ));
            }
            Err(e) => {
                let _ = tx.send(LlmEvent::Done(false, format!("'ollama pull' failed: {}", e)));
            }
        }
    });
}

/// Start the Ollama daemon in the background, then report back after a short
/// wait so the caller can re-scan the server.
pub fn serve_async(tx: Sender<LlmEvent>) {    thread::spawn(move || {
        match std::process::Command::new("ollama")
            .arg("serve")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            Ok(_) => {
                let _ = tx.send(LlmEvent::Line(
                    "Started 'ollama serve' in the background. Waiting for it to come up...".to_string(),
                ));
                thread::sleep(Duration::from_secs(3));
                let _ = tx.send(LlmEvent::Done(true, "Ollama server started.".to_string()));
            }
            Err(e) => {
                let _ = tx.send(LlmEvent::Done(
                    false,
                    format!("Could not start Ollama: {}", e),
                ));
            }
        }
    });
}

/// Run a shell command (install scripts, etc.) and stream its output back.
pub fn run_shell_async(cmd: &str, label: &str, tx: Sender<LlmEvent>) {
    let cmd = cmd.to_string();
    let label = label.to_string();
    thread::spawn(move || {
        let mut child = match std::process::Command::new("sh")
            .arg("-c")
            .arg(&cmd)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                let _ = tx.send(LlmEvent::Done(false, format!("Could not run: {e}")));
                return;
            }
        };
        let _ = tx.send(LlmEvent::Line(label));
        stream_stdout_stderr(&mut child, &tx);
        match child.wait() {
            Ok(s) if s.success() => {
                let _ = tx.send(LlmEvent::Done(true, "Done.".to_string()));
            }
            Ok(s) => {
                let _ = tx.send(LlmEvent::Done(false, format!("Command exited with {s}")));
            }
            Err(e) => {
                let _ = tx.send(LlmEvent::Done(false, format!("Command failed: {e}")));
            }
        }
    });
}

fn stream_stdout_stderr(child: &mut std::process::Child, tx: &Sender<LlmEvent>) {
    let out = child.stdout.take();
    let err = child.stderr.take();
    if let Some(mut o) = out {
        let tx2 = tx.clone();
        thread::spawn(move || {
            for line in std::io::BufReader::new(&mut o).lines().map_while(Result::ok) {
                let line = line.trim().to_string();
                if !line.is_empty() {
                    let _ = tx2.send(LlmEvent::Line(line));
                }
            }
        });
    }
    if let Some(mut e) = err {
        let tx3 = tx.clone();
        thread::spawn(move || {
            for line in std::io::BufReader::new(&mut e).lines().map_while(Result::ok) {
                let line = line.trim().to_string();
                if !line.is_empty() {
                    let _ = tx3.send(LlmEvent::Line(line));
                }
            }
        });
    }
}
