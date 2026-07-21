pub mod ai;
pub mod commands;
pub mod config;
pub mod events;
pub mod logging;
pub mod speech;
pub mod state;
pub mod tools;
pub mod utils;

use state::AppState;
use std::sync::Arc;
use tauri::Manager;
use tokio::sync::RwLock;

/// Shared application state wrapped in Arc<RwLock<>> for thread-safe access.
pub type SharedState = Arc<RwLock<AppState>>;

/// Creates the shared application state during app setup.
/// Dependency injection root — all components receive their dependencies here.
pub fn create_shared_state() -> SharedState {
    let settings = config::Settings::load().unwrap_or_default();
    let state = AppState::new(settings);
    Arc::new(RwLock::new(state))
}

// ---------------------------------------------------------------------------
// Tauri Commands
// ---------------------------------------------------------------------------

#[tauri::command]
async fn get_status(state: tauri::State<'_, SharedState>) -> Result<serde_json::Value, String> {
    let app_state = state.read().await;
    Ok(serde_json::json!({
        "ai_provider": app_state.settings.ai_provider,
        "voice_enabled": app_state.settings.voice_enabled,
        "listening": false,
        "speaking": false,
    }))
}

#[tauri::command]
async fn send_message(
    state: tauri::State<'_, SharedState>,
    _message: String,
) -> Result<String, String> {
    let _app_state = state.read().await;
    // TODO: Route message through AI provider or preset command handler.
    log::info!("Received message from frontend: {}", _message);
    Ok("Message received (AI not yet implemented).".into())
}

#[tauri::command]
async fn execute_tool(
    state: tauri::State<'_, SharedState>,
    tool_name: String,
    input: String,
) -> Result<serde_json::Value, String> {
    let app_state = state.read().await;
    let result = app_state.tool_registry.execute(&tool_name, &input);
    Ok(serde_json::json!(result))
}

#[tauri::command]
async fn get_settings(state: tauri::State<'_, SharedState>) -> Result<serde_json::Value, String> {
    let app_state = state.read().await;
    Ok(serde_json::to_value(&app_state.settings).map_err(|e| e.to_string())?)
}

#[tauri::command]
async fn update_settings(
    state: tauri::State<'_, SharedState>,
    settings: serde_json::Value,
) -> Result<(), String> {
    let new_settings: config::Settings =
        serde_json::from_value(settings).map_err(|e| e.to_string())?;
    {
        let mut app_state = state.write().await;
        app_state.settings = new_settings.clone();
    }
    new_settings.save().map_err(|e| e.to_string())?;
    log::info!("Settings updated");
    Ok(())
}

#[tauri::command]
async fn get_conversation(
    state: tauri::State<'_, SharedState>,
) -> Result<serde_json::Value, String> {
    let app_state = state.read().await;
    let history: Vec<serde_json::Value> = app_state
        .conversation_history
        .iter()
        .map(|entry| {
            serde_json::json!({
                "role": entry.role,
                "content": entry.content,
                "timestamp": entry.timestamp.to_rfc3339(),
            })
        })
        .collect();
    Ok(serde_json::json!(history))
}

#[tauri::command]
async fn list_tools(state: tauri::State<'_, SharedState>) -> Result<serde_json::Value, String> {
    let app_state = state.read().await;
    let tools: Vec<serde_json::Value> = app_state
        .tool_registry
        .list_tools()
        .into_iter()
        .map(|(name, desc)| {
            serde_json::json!({
                "name": name,
                "description": desc,
            })
        })
        .collect();
    Ok(serde_json::json!(tools))
}

// ---------------------------------------------------------------------------
// App Entry Point
// ---------------------------------------------------------------------------

/// Initialise and run the Tauri application.
/// All dependencies are created here and injected into Tauri's managed state.
pub fn run() {
    let shared_state = create_shared_state();
    let app_state = shared_state.blocking_read();

    // Register default tools.
    // TODO: Make tool registration configurable.
    app_state
        .tool_registry
        .register(Box::new(tools::browser_tool::BrowserTool));
    app_state
        .tool_registry
        .register(Box::new(tools::app_launcher_tool::AppLauncherTool));
    app_state
        .tool_registry
        .register(Box::new(tools::file_tool::FileTool));
    app_state
        .tool_registry
        .register(Box::new(tools::terminal_tool::TerminalTool));

    // Register default AI providers.
    // TODO: Make provider registration configurable via settings.
    app_state
        .ai_manager
        .register(Box::new(ai::manager::OpenCodeProvider));
    app_state
        .ai_manager
        .register(Box::new(ai::manager::OpenRouterProvider));

    // Set the default AI provider from settings.
    let provider_str = app_state.settings.ai_provider.clone();
    let provider_kind = match provider_str.to_lowercase().as_str() {
        "opencode" => ai::provider::ProviderKind::OpenCode,
        "openrouter" => ai::provider::ProviderKind::OpenRouter,
        "openai" => ai::provider::ProviderKind::OpenAI,
        "anthropic" => ai::provider::ProviderKind::Anthropic,
        "ollama" => ai::provider::ProviderKind::Ollama,
        _ => ai::provider::ProviderKind::OpenCode,
    };
    let _ = app_state.ai_manager.set_active(provider_kind);

    // Release the read lock before Tauri setup.
    drop(app_state);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(shared_state)
        .invoke_handler(tauri::generate_handler![
            get_status,
            send_message,
            execute_tool,
            get_settings,
            update_settings,
            get_conversation,
            list_tools,
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run Tauri application");
}
