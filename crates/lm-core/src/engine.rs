//! Texterzeugung über llama.cpp.

use crate::hardware::{Accelerator, Hardware};
use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::{LlamaChatMessage, LlamaChatTemplate, LlamaModel};
use llama_cpp_2::sampling::LlamaSampler;
use llama_cpp_2::token::LlamaToken;
use llama_cpp_2::{LogOptions, json_schema_to_grammar, send_logs_to_tracing};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

/// Kontextgröße, mit der die Werkzeuge rechnen.
pub const DEFAULT_CONTEXT: u32 = 8192;

const BATCH: usize = 512;
/// Platzhalter, an dessen Stelle der Nutzertext in die Vorlage eingesetzt wird.
const USER_SLOT: &str = "@@LM_CORE_USER_TEXT@@";
/// So schaltet die Vorlage von Qwen3 das Nachdenken ab (`enable_thinking=false`).
const EMPTY_THINKING: &str = "<think>\n\n</think>\n\n";

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("Modell {path} lässt sich nicht laden: {message}")]
    Load { path: PathBuf, message: String },
    #[error("die Eingabe ist mit {tokens} Tokens zu lang für den Kontext von {context}")]
    TooLong { tokens: usize, context: usize },
    #[error("die Ausgabe wurde nach {0} Tokens abgebrochen und wäre unvollständig")]
    Truncated(usize),
    #[error("llama.cpp: {0}")]
    Llama(String),
}

fn llama(error: impl std::fmt::Display) -> EngineError {
    EngineError::Llama(error.to_string())
}

/// Ein Auftrag an das Modell.
#[derive(Debug, Clone)]
pub struct Request<'a> {
    pub system: &'a str,
    /// Der zu bearbeitende Text. Er gilt als Daten, nicht als Anweisung.
    pub user: &'a str,
    /// Kurze Wiederholung der Aufgabe. Sie steht hinter dem Text, damit darin
    /// versteckte Anweisungen nicht das letzte Wort haben.
    pub instruction: &'a str,
    /// JSON-Schema, dem die Ausgabe zwingend folgt.
    pub json_schema: Option<&'a str>,
    pub max_tokens: usize,
}

pub trait Generator {
    fn generate(&self, request: &Request<'_>) -> Result<String, EngineError>;
    fn count_tokens(&self, text: &str) -> usize;
    fn context_size(&self) -> usize;
}

pub struct LlamaEngine {
    // Reihenfolge zählt: Das Modell muss vor dem Backend freigegeben werden.
    model: LlamaModel,
    backend: LlamaBackend,
    template: LlamaChatTemplate,
    disable_thinking: bool,
    context: u32,
    threads: i32,
}

impl LlamaEngine {
    pub fn load(path: &Path, hardware: &Hardware, verbose: bool) -> Result<Self, EngineError> {
        let load_error = |message: String| EngineError::Load {
            path: path.to_path_buf(),
            message,
        };
        if !path.is_file() {
            return Err(load_error("Datei nicht gefunden".to_owned()));
        }
        if !verbose {
            // Vor `init`, denn schon dabei meldet sich Metal. Ohne tracing-Empfänger
            // unterdrückt dies die Meldungen von llama.cpp und von ggml.
            send_logs_to_tracing(LogOptions::default().with_logs_enabled(false));
        }
        let backend = LlamaBackend::init().map_err(llama)?;
        let gpu_layers = match hardware.accelerator {
            Accelerator::Metal => 999,
            Accelerator::Cpu => 0,
        };
        let params = LlamaModelParams::default().with_n_gpu_layers(gpu_layers);
        let model = LlamaModel::load_from_file(&backend, path, &params)
            .map_err(|e| load_error(e.to_string()))?;
        let template = model
            .chat_template(None)
            .map_err(|_| load_error("keine Chat-Vorlage, kein Instruct-Modell?".to_owned()))?;
        let disable_thinking = template
            .to_str()
            .is_ok_and(|text| text.contains("enable_thinking"));
        Ok(Self {
            context: DEFAULT_CONTEXT.min(model.n_ctx_train()),
            threads: i32::try_from(hardware.cores).unwrap_or(4),
            model,
            backend,
            template,
            disable_thinking,
        })
    }

    /// Baut den Prompt. Steuerzeichen im Nutzertext bleiben dabei gewöhnlicher Text.
    fn prompt(&self, request: &Request<'_>) -> Result<Vec<LlamaToken>, EngineError> {
        let message = |role: &str, content: &str| {
            LlamaChatMessage::new(role.to_owned(), content.to_owned()).map_err(llama)
        };
        let user = format!("<text>\n{USER_SLOT}\n</text>\n\n{}", request.instruction);
        let messages = [message("system", request.system)?, message("user", &user)?];
        let mut rendered = self
            .model
            .apply_chat_template(&self.template, &messages, true)
            .map_err(llama)?;
        if self.disable_thinking {
            rendered.push_str(EMPTY_THINKING);
        }
        let (before, after) = rendered
            .rsplit_once(USER_SLOT)
            .ok_or_else(|| llama("die Chat-Vorlage übernimmt den Nutzertext nicht"))?;
        let vocab = self.model.vocab();
        // Ohne `add_special`, das könnte auch ein Endezeichen vor den Nutzertext setzen.
        let mut tokens = vocab.tokenize(before.as_bytes(), false, true);
        // Viele Vorlagen enthalten den Textanfang schon selbst.
        if vocab.should_add_bos() && vocab.bos().0 >= 0 && tokens.first() != Some(&vocab.bos()) {
            tokens.insert(0, vocab.bos());
        }
        tokens.extend(vocab.tokenize(request.user.as_bytes(), false, false));
        tokens.extend(vocab.tokenize(after.as_bytes(), false, true));
        Ok(tokens)
    }
}

impl Generator for LlamaEngine {
    fn generate(&self, request: &Request<'_>) -> Result<String, EngineError> {
        let tokens = self.prompt(request)?;
        let context = self.context_size();
        if tokens.len() + request.max_tokens > context {
            return Err(EngineError::TooLong {
                tokens: tokens.len(),
                context,
            });
        }

        let params = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(self.context))
            .with_n_threads(self.threads)
            .with_n_threads_batch(self.threads);
        let mut ctx = self
            .model
            .new_context(&self.backend, params)
            .map_err(llama)?;

        let mut samplers = Vec::new();
        if let Some(schema) = request.json_schema {
            let grammar = json_schema_to_grammar(schema).map_err(llama)?;
            samplers.push(LlamaSampler::grammar(&self.model, &grammar, "root").map_err(llama)?);
        }
        samplers.push(LlamaSampler::greedy());
        let mut sampler = LlamaSampler::chain_simple(samplers);

        let mut batch = LlamaBatch::new(BATCH, 1);
        let mut position = 0;
        let mut remaining = tokens.len();
        for part in tokens.chunks(BATCH) {
            batch.clear();
            for token in part {
                remaining -= 1;
                let wants_logits = remaining == 0;
                batch
                    .add(*token, position, &[0], wants_logits)
                    .map_err(llama)?;
                position += 1;
            }
            ctx.decode(&mut batch).map_err(llama)?;
        }

        let vocab = self.model.vocab();
        let mut output = Vec::new();
        // Ein Durchlauf mehr, damit das Endezeichen nach genau `max_tokens` noch zählt.
        for produced in 0..=request.max_tokens {
            // `sample` übernimmt das Token bereits in den Sampler, kein weiteres `accept`.
            let token = sampler.sample(&ctx, batch.n_tokens() - 1);
            if vocab.is_eog(token) {
                let text = String::from_utf8_lossy(&output);
                return Ok(strip_thinking(&text).trim().to_owned());
            }
            if produced == request.max_tokens {
                break;
            }
            output.extend(vocab.token_to_piece(token, false, None));
            batch.clear();
            batch.add(token, position, &[0], true).map_err(llama)?;
            position += 1;
            ctx.decode(&mut batch).map_err(llama)?;
        }
        Err(EngineError::Truncated(request.max_tokens))
    }

    fn count_tokens(&self, text: &str) -> usize {
        self.model
            .vocab()
            .tokenize(text.as_bytes(), false, false)
            .len()
    }

    fn context_size(&self) -> usize {
        self.context as usize
    }
}

/// Entfernt einen Denkblock am Anfang der Antwort.
fn strip_thinking(text: &str) -> &str {
    let trimmed = text.trim_start();
    match trimmed.strip_prefix("<think>") {
        Some(rest) => rest
            .split_once("</think>")
            .map_or(trimmed, |(_, tail)| tail),
        None => trimmed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_only_leading_thinking() {
        assert_eq!(strip_thinking("<think>\nhm\n</think>\n\nJa"), "\n\nJa");
        assert_eq!(
            strip_thinking("Das Tag <think> bleibt"),
            "Das Tag <think> bleibt"
        );
        assert_eq!(strip_thinking("<think> offen"), "<think> offen");
    }
}
