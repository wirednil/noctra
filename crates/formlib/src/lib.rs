//! Noctra FormLib - FDL2 y Nilix XML Form Processing
//!
//! Maneja la carga, validación y ejecución de formularios declarativos.
//! Soporta el formato FDL2 (TOML/JSON) de Noctra y el formato XML de Nilix.

pub mod forms;
pub mod graph;
pub mod loader;
pub mod validation;
pub mod xml_loader;

pub use forms::*;
pub use graph::{FormGraph, GraphNavigator, NodeDefinition, NodeType};
pub use loader::{load_form, load_form_from_path};
pub use validation::ValidationError;
pub use xml_loader::load_from_xml;
