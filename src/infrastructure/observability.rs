use opentelemetry::{global, sdk::trace::Tracer, trace::TracerProvider};
use tracing::info;

pub struct ObservabilityService {
    tracer: Tracer,
}

impl ObservabilityService {
    pub fn new(jaeger_endpoint: Option<String>) -> Result<Self, Box<dyn std::error::Error>> {
        let tracer = if let Some(endpoint) = &jaeger_endpoint {
            let tracer = opentelemetry_jaeger::new_agent_pipeline()
                .with_endpoint(endpoint)
                .with_service_name("zitm-backend")
                .install_simple()?;
            info!("Jaeger tracing initialized with endpoint: {}", endpoint);
            tracer
        } else {
            // Create a simple tracer without exporter for now
            let tracer = opentelemetry::sdk::trace::TracerProvider::builder()
                .build()
                .tracer("zitm-backend");
            info!("Simple tracing initialized");
            tracer
        };

        Ok(Self { tracer })
    }

    pub fn get_tracer(&self) -> &Tracer {
        &self.tracer
    }

    pub fn shutdown(&self) {
        global::shutdown_tracer_provider();
        info!("Tracing shutdown complete");
    }
}
