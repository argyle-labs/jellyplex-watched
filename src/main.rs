plugin_toolkit::instrument::bootstrap!();
use plugin_toolkit::plugin::PluginServer;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    PluginServer::named("jellyplex-watched", plugin_toolkit::plugin_version!())
        .service(jellyplex_watched::JellyplexWatchedServiceBackend::new(
            "jellyplex-watched",
        ))
        .serve()
}
