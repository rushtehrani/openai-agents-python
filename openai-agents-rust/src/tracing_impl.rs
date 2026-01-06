//! Tracing implementation for agent runs.

use uuid::Uuid;

/// Generate a new trace ID.
pub fn gen_trace_id() -> String {
    Uuid::new_v4().to_string()
}

/// Generate a new span ID.
pub fn gen_span_id() -> String {
    Uuid::new_v4().to_string()
}

/// Trace data for an agent run.
#[derive(Debug, Clone)]
pub struct Trace {
    pub id: String,
    pub spans: Vec<Span>,
}

impl Trace {
    /// Create a new trace.
    pub fn new() -> Self {
        Self {
            id: gen_trace_id(),
            spans: Vec::new(),
        }
    }
}

impl Default for Trace {
    fn default() -> Self {
        Self::new()
    }
}

/// Span data for a single operation.
#[derive(Debug, Clone)]
pub struct Span {
    pub id: String,
    pub trace_id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub start_time: chrono::DateTime<chrono::Utc>,
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
}

impl Span {
    /// Create a new span.
    pub fn new(trace_id: String, name: String) -> Self {
        Self {
            id: gen_span_id(),
            trace_id,
            parent_id: None,
            name,
            start_time: chrono::Utc::now(),
            end_time: None,
        }
    }

    /// End the span.
    pub fn end(&mut self) {
        self.end_time = Some(chrono::Utc::now());
    }
}
