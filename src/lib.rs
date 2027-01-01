use plugin_toolkit::service::{Runtime, ServiceBackend, ServiceCapability};

#[derive(Debug, Clone)]
pub struct JellyplexWatchedServiceBackend {
    provider: &'static str,
}

impl JellyplexWatchedServiceBackend {
    pub fn new(provider: &'static str) -> Self {
        Self { provider }
    }
}

impl ServiceBackend for JellyplexWatchedServiceBackend {
    fn provider(&self) -> &str {
        self.provider
    }

    fn runtimes(&self) -> Vec<Runtime> {
        vec![Runtime::Docker, Runtime::Podman, Runtime::Lxc, Runtime::Vm]
    }

    fn capabilities(&self) -> Vec<ServiceCapability> {
        Vec::new()
    }
    fn default_port(&self) -> u16 {
        0
    }
    fn data_paths(&self) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_backend_declares_no_port_no_data_paths() {
        let b = JellyplexWatchedServiceBackend::new("jellyplex-watched");
        assert_eq!(b.provider(), "jellyplex-watched");
        assert_eq!(b.default_port(), 0);
        assert_eq!(b.data_paths(), Vec::<String>::new());
        assert_eq!(b.capabilities(), Vec::<ServiceCapability>::new());
    }
}
