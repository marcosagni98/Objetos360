pub mod cervantes;
pub mod duo;
pub mod quijote;
pub mod sancho;
pub mod windmill;

use crate::model::AsciiModel;
use cervantes::CervantesModel;
use duo::QuijoteSanchoDuoModel;
use quijote::DonQuijoteModel;
use sancho::SanchoPanzaModel;
use windmill::WindmillModel;

/// Returns instances of all registered 3D ASCII sculptures for CLI discovery and dispatch.
pub fn all_models() -> Vec<Box<dyn AsciiModel>> {
    vec![
        Box::new(CervantesModel),
        Box::new(WindmillModel),
        Box::new(DonQuijoteModel),
        Box::new(SanchoPanzaModel),
        Box::new(QuijoteSanchoDuoModel),
    ]
}

/// Resolves a registered model by its primary CLI identifier or any accepted alias (case-insensitive).
pub fn find_model(query: &str) -> Option<Box<dyn AsciiModel>> {
    let needle = query.trim().to_ascii_lowercase();
    for model in all_models() {
        if model.id() == needle || model.aliases().iter().any(|&alias| alias == needle) {
            return Some(model);
        }
    }
    None
}
