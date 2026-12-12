//! Estructuras de formularios FDL2 / Nilix XML
//!
//! Define los tipos de datos principales para representar formularios
//! declarativos. Soporta tanto el formato FDL2 (TOML/JSON) de Noctra
//! como el formato XML de Nilix.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Opción de Select
// ---------------------------------------------------------------------------

/// Una opción de un campo Select o MultiSelect
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SelectOption {
    /// Valor interno (lo que se guarda en la BD)
    pub value: String,
    /// Etiqueta visible para el usuario
    pub label: String,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }

    /// Convierte un string simple en opción donde value == label
    pub fn from_str(s: impl Into<String>) -> Self {
        let s = s.into();
        Self {
            value: s.clone(),
            label: s,
        }
    }
}

// ---------------------------------------------------------------------------
// Tipo de campo
// ---------------------------------------------------------------------------

/// Tipo de campo de formulario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FieldType {
    /// Texto libre
    Text,

    /// Número entero
    Int,

    /// Número de punto flotante
    Float,

    /// Número genérico (formato nilix — puede ser int o float según la BD)
    Number,

    /// Booleano / checkbox
    Boolean,

    /// Fecha (YYYY-MM-DD)
    Date,

    /// Fecha y hora (YYYY-MM-DD HH:MM:SS)
    DateTime,

    /// Email
    Email,

    /// Contraseña (valor oculto)
    Password,

    /// Selección única con opciones predefinidas
    Select { options: Vec<SelectOption> },

    /// Selección múltiple
    MultiSelect {
        options: Vec<SelectOption>,
        max_selections: Option<usize>,
    },

    /// Área de texto multilínea
    TextArea { rows: usize },
}

// ---------------------------------------------------------------------------
// Validaciones de campo
// ---------------------------------------------------------------------------

/// Validaciones específicas de un campo
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FieldValidations {
    /// Valor mínimo (números y fechas)
    pub min: Option<String>,

    /// Valor máximo (números y fechas)
    pub max: Option<String>,

    /// Patrón regex
    pub pattern: Option<String>,

    /// Longitud mínima
    pub min_length: Option<usize>,

    /// Longitud máxima
    pub max_length: Option<usize>,

    /// Lista de valores permitidos
    pub allowed_values: Option<Vec<String>>,

    /// Expresión de validación cruzada entre campos (ej: "this >= fecha")
    pub check: Option<String>,

    /// Mensaje de error personalizado para la validación cruzada
    pub check_message: Option<String>,
}

// ---------------------------------------------------------------------------
// Lookup entre tablas (in-table)
// ---------------------------------------------------------------------------

/// Copia de campo entre tablas en un lookup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldCopy {
    /// Campo origen en la tabla de lookup
    pub from: String,
    /// Campo destino en el formulario
    pub to: String,
}

/// Configuración de lookup entre tablas (nilix <in-table>)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InTableConfig {
    /// Tabla de origen (uso interno)
    pub table: Option<String>,
    /// URL de API de origen (uso web/REST)
    pub url: Option<String>,
    /// Campo clave en la tabla de origen
    pub key: String,
    /// Campo a mostrar al usuario
    pub display: String,
    /// Campos a copiar cuando se selecciona un registro
    pub copies: Vec<FieldCopy>,
}

// ---------------------------------------------------------------------------
// Campo de formulario
// ---------------------------------------------------------------------------

/// Definición de un campo de formulario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormField {
    /// Etiqueta visual del campo
    pub label: String,

    /// Tipo de datos del campo
    pub field_type: FieldType,

    /// Campo requerido
    pub required: bool,

    /// Ancho lógico del campo (FDL2)
    pub width: Option<usize>,

    /// Tamaño de visualización en caracteres (nilix size="")
    pub size: Option<usize>,

    /// Valor por defecto ("today" para fecha actual)
    pub default: Option<String>,

    /// Validaciones del campo
    pub validations: Option<FieldValidations>,

    /// Campo clave primaria (nilix keyField="true")
    pub key_field: bool,

    /// ID de mensaje de ayuda (nilix help="MSG_ID")
    pub help_ref: Option<String>,

    /// Campo de solo lectura
    pub readonly: bool,

    /// Excluir de navegación por Tab
    pub skip: bool,

    /// Configuración de lookup entre tablas (nilix <in-table>)
    pub in_table: Option<InTableConfig>,
}

impl Default for FormField {
    fn default() -> Self {
        Self {
            label: String::new(),
            field_type: FieldType::Text,
            required: false,
            width: None,
            size: None,
            default: None,
            validations: None,
            key_field: false,
            help_ref: None,
            readonly: false,
            skip: false,
            in_table: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Layout de formulario
// ---------------------------------------------------------------------------

/// Tipo de contenedor de layout
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContainerType {
    Horizontal,
    Vertical,
}

/// Contenedor de layout que agrupa campos
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutContainer {
    /// Orientación del contenedor
    pub container_type: ContainerType,
    /// Etiqueta visual opcional del grupo
    pub label: Option<String>,
    /// Nodos hijos (campos o sub-contenedores)
    pub children: Vec<LayoutNode>,
}

/// Nodo del árbol de layout de un formulario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LayoutNode {
    /// Referencia a un campo por su ID
    Field(String),
    /// Contenedor con hijos
    Container(LayoutContainer),
}

// ---------------------------------------------------------------------------
// Acción de formulario
// ---------------------------------------------------------------------------

/// Tipo de acción
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionType {
    Query,
    Insert,
    Update,
    Delete,
    Script,
    ApiCall,
}

/// Tipo de parámetros SQL
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParamType {
    /// Parámetros posicionados ($1, $2)
    Positional,
    /// Parámetros nombrados (:name)
    Named,
}

/// Acción asociada a un formulario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormAction {
    /// Tipo de acción
    pub action_type: ActionType,

    /// Consulta SQL asociada
    pub sql: Option<String>,

    /// Parámetros que usa la acción
    pub params: Option<Vec<String>>,

    /// Tipo de parámetros
    pub param_type: ParamType,

    /// Endpoint HTTP (nilix action="")
    pub endpoint: Option<String>,
}

impl Default for FormAction {
    fn default() -> Self {
        Self {
            action_type: ActionType::Query,
            sql: None,
            params: None,
            param_type: ParamType::Named,
            endpoint: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Configuración de UI y paginación
// ---------------------------------------------------------------------------

/// Layout de disposición de campos
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LayoutType {
    Single,
    Double,
    Flexible,
}

/// Configuración de interfaz de usuario
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub width: Option<usize>,
    pub height: Option<usize>,
    pub layout: Option<LayoutType>,
    pub theme: Option<String>,
    pub buttons: Option<Vec<String>>,
}

/// Configuración de paginación
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationConfig {
    pub page_size: Option<usize>,
    pub order_by: Option<Vec<String>>,
    pub default_filters: Option<HashMap<String, String>>,
}

// ---------------------------------------------------------------------------
// Formulario completo
// ---------------------------------------------------------------------------

/// Formulario completo — soporta FDL2 (TOML/JSON) y Nilix XML
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Form {
    /// Título visible del formulario
    pub title: String,

    /// ID del formulario (nilix id="")
    pub id: Option<String>,

    /// Esquema / base de datos (nilix database="")
    pub schema: Option<String>,

    /// Tabla principal de datos (nilix table="")
    pub table: Option<String>,

    /// Handler de backend (nilix handler="")
    pub handler: Option<String>,

    /// Endpoint HTTP para submit (nilix action="")
    pub endpoint: Option<String>,

    /// Descripción del formulario
    pub description: Option<String>,

    /// Campos del formulario indexados por ID
    pub fields: HashMap<String, FormField>,

    /// Acciones disponibles indexadas por nombre
    pub actions: HashMap<String, FormAction>,

    /// Mensajes de ayuda/i18n (nilix <messages>)
    pub messages: Option<HashMap<String, String>>,

    /// Texto de confirmación (nilix <confirm>delete</confirm>)
    pub confirm: Option<String>,

    /// Mostrar barra de estado
    pub display_status: bool,

    /// Árbol de layout ordenado (nilix <layout> con <container>)
    pub layout_nodes: Vec<LayoutNode>,

    /// Configuración de UI (FDL2)
    pub ui_config: Option<UiConfig>,

    /// Configuración de paginación (FDL2)
    pub pagination: Option<PaginationConfig>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            title: String::new(),
            id: None,
            schema: None,
            table: None,
            handler: None,
            endpoint: None,
            description: None,
            fields: HashMap::new(),
            actions: HashMap::new(),
            messages: None,
            confirm: None,
            display_status: false,
            layout_nodes: Vec::new(),
            ui_config: None,
            pagination: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Contexto y resultado de ejecución
// ---------------------------------------------------------------------------

/// Contexto de ejecución de formulario
#[derive(Debug, Clone)]
pub struct FormExecutionContext {
    pub session_vars: HashMap<String, String>,
    pub form_params: HashMap<String, String>,
    pub database_url: Option<String>,
}

/// Resultado de ejecución de formulario
#[derive(Debug, Clone)]
pub struct FormExecutionResult {
    pub success: bool,
    pub message: String,
    pub data: Option<noctra_core::ResultSet>,
    pub insert_id: Option<i64>,
    pub affected_rows: Option<u64>,
}
