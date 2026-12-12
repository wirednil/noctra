//! Parser XML de formularios Nilix
//!
//! Porta la lógica de parsing de `XmlParser.js` y `app.js` de Nilix a Rust,
//! usando quick-xml. Convierte el formato XML de Nilix al modelo `Form` de Noctra.
//!
//! ## Formato XML soportado
//!
//! ```xml
//! <form id="clientes" title="Clientes" database="app" table="clientes">
//!   <form-attributes>
//!     <window border="single"/>
//!     <confirm>delete</confirm>
//!     <display-status>true</display-status>
//!     <messages>
//!       <message id="HELP_X">Texto de ayuda</message>
//!     </messages>
//!   </form-attributes>
//!   <layout>
//!     <container type="horizontal">
//!       <field id="id" label="ID" type="number" keyField="true" size="5" help="HELP_X">
//!         <validation><min>1</min></validation>
//!       </field>
//!     </container>
//!     <field id="nombre" label="Nombre" type="text" size="40">
//!       <validation><required>true</required></validation>
//!     </field>
//!     <field id="prov" label="Prov" type="select">
//!       <options>
//!         <option value="B">Buenos Aires</option>
//!       </options>
//!     </field>
//!     <field id="ref" type="number">
//!       <in-table table="otros" key="id" display="nombre">
//!         <copy from="nombre" to="ref_nombre"/>
//!       </in-table>
//!     </field>
//!   </layout>
//! </form>
//! ```

use quick_xml::events::attributes::Attributes;
use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};
use std::collections::HashMap;

use crate::forms::{
    ActionType, ContainerType, FieldCopy, FieldType, FieldValidations, Form, FormAction, FormField,
    InTableConfig, LayoutContainer, LayoutNode, SelectOption,
};
use crate::loader::{LoadError, LoadResult};

// ---------------------------------------------------------------------------
// Punto de entrada público
// ---------------------------------------------------------------------------

/// Carga un formulario desde una cadena XML en formato Nilix
pub fn load_from_xml(content: &str, source: &str) -> LoadResult<Form> {
    // Sin trim por evento: desde quick-xml 0.38 el texto llega partido en cada `&ref;`
    // y recortar cada pedazo se comería los espacios junto a las entidades.
    // read_text recorta el valor completo.
    let mut reader = Reader::from_str(content);

    let mut form = Form::default();
    let mut buf = Vec::new();
    let mut found = false;

    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) if e.name().as_ref() == b"form" => {
                parse_form_attrs(e.attributes(), &mut form, source)?;
                parse_form_body(&mut reader, &mut form, source)?;
                found = true;
                break;
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }

    if !found {
        return Err(LoadError::ParseError(
            source.to_string(),
            "No se encontró elemento raíz <form>".to_string(),
        ));
    }

    // Si no se definieron acciones, generar una por defecto
    if form.actions.is_empty() {
        form.actions.insert(
            "submit".to_string(),
            FormAction {
                action_type: ActionType::Insert,
                endpoint: form.endpoint.clone(),
                ..Default::default()
            },
        );
    }

    Ok(form)
}

// ---------------------------------------------------------------------------
// Parseo del formulario raíz
// ---------------------------------------------------------------------------

fn parse_form_attrs(attrs: Attributes<'_>, form: &mut Form, source: &str) -> LoadResult<()> {
    for attr in attrs.flatten() {
        let key = attr.key.as_ref().to_vec();
        let val = attr
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|e| xml_err(source, &e.to_string()))?
            .to_string();
        match key.as_slice() {
            b"id" => form.id = Some(val),
            b"title" => form.title = val,
            b"database" => form.schema = Some(val),
            b"table" => form.table = Some(val),
            b"handler" => form.handler = Some(val),
            b"action" => form.endpoint = Some(val),
            _ => {}
        }
    }
    Ok(())
}

fn parse_form_body(reader: &mut Reader<&[u8]>, form: &mut Form, source: &str) -> LoadResult<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"form-attributes" => parse_form_attributes_block(reader, form, source)?,
                b"layout" => {
                    form.layout_nodes = parse_layout_children(reader, form, source)?;
                }
                _ => skip_element(reader, e, source)?,
            },
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// <form-attributes>
// ---------------------------------------------------------------------------

fn parse_form_attributes_block(
    reader: &mut Reader<&[u8]>,
    form: &mut Form,
    source: &str,
) -> LoadResult<()> {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"messages" => form.messages = Some(parse_messages(reader, source)?),
                b"confirm" => form.confirm = Some(read_text(reader, source)?),
                b"display-status" => {
                    form.display_status = read_text(reader, source)?.trim() == "true";
                }
                _ => skip_element(reader, e, source)?,
            },
            // <window border="single"/> es self-closing, ignoramos sus atributos por ahora
            Ok(Event::Empty(_)) => {}
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// <messages>
// ---------------------------------------------------------------------------

fn parse_messages(reader: &mut Reader<&[u8]>, source: &str) -> LoadResult<HashMap<String, String>> {
    let mut messages = HashMap::new();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) if e.name().as_ref() == b"message" => {
                let mut id = String::new();
                for attr in e.attributes().flatten() {
                    if attr.key.as_ref() == b"id" {
                        id = attr
                            .normalized_value(XmlVersion::Implicit1_0)
                            .map_err(|e| xml_err(source, &e.to_string()))?
                            .to_string();
                    }
                }
                let text = read_text(reader, source)?;
                if !id.is_empty() {
                    messages.insert(id, text);
                }
            }
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }
    Ok(messages)
}

// ---------------------------------------------------------------------------
// <layout> y <container> — recursivo
// ---------------------------------------------------------------------------

/// Parsea los hijos de <layout> o de <container>: puede haber <field> y <container>
fn parse_layout_children(
    reader: &mut Reader<&[u8]>,
    form: &mut Form,
    source: &str,
) -> LoadResult<Vec<LayoutNode>> {
    let mut nodes = Vec::new();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"field" => {
                    let (id, field) = parse_field(reader, e.attributes(), source)?;
                    nodes.push(LayoutNode::Field(id.clone()));
                    form.fields.insert(id, field);
                }
                b"container" => {
                    let container = parse_container(reader, e.attributes(), form, source)?;
                    nodes.push(LayoutNode::Container(container));
                }
                _ => skip_element(reader, e, source)?,
            },
            // <field .../> self-closing (sin hijos)
            Ok(Event::Empty(ref e)) if e.name().as_ref() == b"field" => {
                let (id, field) = parse_field_attrs_only(e.attributes(), source)?;
                nodes.push(LayoutNode::Field(id.clone()));
                form.fields.insert(id, field);
            }
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }
    Ok(nodes)
}

fn parse_container(
    reader: &mut Reader<&[u8]>,
    attrs: Attributes<'_>,
    form: &mut Form,
    source: &str,
) -> LoadResult<LayoutContainer> {
    let mut container_type = ContainerType::Horizontal;
    let mut label = None;

    for attr in attrs.flatten() {
        let key = attr.key.as_ref().to_vec();
        let val = attr
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|e| xml_err(source, &e.to_string()))?
            .to_string();
        match key.as_slice() {
            b"type" => {
                container_type = if val.to_lowercase() == "vertical" {
                    ContainerType::Vertical
                } else {
                    ContainerType::Horizontal
                };
            }
            b"label" => label = Some(val),
            _ => {}
        }
    }

    // Parseo recursivo: los hijos del container son layout_nodes
    let children = parse_layout_children(reader, form, source)?;

    Ok(LayoutContainer {
        container_type,
        label,
        children,
    })
}

// ---------------------------------------------------------------------------
// <field> con hijos (validation, options, in-table)
// ---------------------------------------------------------------------------

/// Parsea un <field> con posibles elementos hijos
fn parse_field(
    reader: &mut Reader<&[u8]>,
    attrs: Attributes<'_>,
    source: &str,
) -> LoadResult<(String, FormField)> {
    let (id, mut field) = parse_field_attrs_core(attrs, source)?;

    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"validation" => {
                    let (required, validations) = parse_validation(reader, source)?;
                    field.required = required;
                    field.validations = Some(validations);
                }
                b"options" => {
                    let options = parse_options(reader, source)?;
                    field.field_type = FieldType::Select { options };
                }
                b"in-table" => {
                    field.in_table = Some(parse_in_table(reader, e.attributes(), source)?);
                }
                _ => skip_element(reader, e, source)?,
            },
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }

    Ok((id, field))
}

/// Parsea un <field .../> sin hijos
fn parse_field_attrs_only(attrs: Attributes<'_>, source: &str) -> LoadResult<(String, FormField)> {
    parse_field_attrs_core(attrs, source)
}

/// Lógica central de lectura de atributos de <field>
fn parse_field_attrs_core(attrs: Attributes<'_>, source: &str) -> LoadResult<(String, FormField)> {
    let mut id = String::new();
    let mut label = String::new();
    let mut type_str = "text".to_string();
    let mut size: Option<usize> = None;
    let mut key_field = false;
    let mut help_ref: Option<String> = None;
    let mut default: Option<String> = None;
    let mut readonly = false;
    let mut skip = false;

    for attr in attrs.flatten() {
        let key = attr.key.as_ref().to_vec();
        let val = attr
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|e| xml_err(source, &e.to_string()))?
            .to_string();
        match key.as_slice() {
            b"id" => id = val,
            b"label" => label = val,
            b"type" => type_str = val,
            b"size" => size = val.parse().ok(),
            b"keyField" => key_field = val == "true",
            b"help" => help_ref = Some(val),
            b"default" => default = Some(val),
            b"readonly" => readonly = val == "true",
            b"skip" => skip = val == "true",
            _ => {}
        }
    }

    let field_type = parse_nilix_field_type(&type_str);

    Ok((
        id,
        FormField {
            label,
            field_type,
            size,
            key_field,
            help_ref,
            default,
            readonly,
            skip,
            ..Default::default()
        },
    ))
}

// ---------------------------------------------------------------------------
// <validation>
// ---------------------------------------------------------------------------

/// Parsea <validation> y devuelve (required, FieldValidations)
fn parse_validation(
    reader: &mut Reader<&[u8]>,
    source: &str,
) -> LoadResult<(bool, FieldValidations)> {
    let mut required = false;
    let mut v = FieldValidations::default();
    let mut buf = Vec::new();

    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let tag = e.name().as_ref().to_vec();
                let text = read_text(reader, source)?;
                match tag.as_slice() {
                    b"required" => required = text == "true",
                    b"min" => v.min = Some(text),
                    b"max" => v.max = Some(text),
                    b"min_length" | b"minLength" => v.min_length = text.parse().ok(),
                    b"max_length" | b"maxLength" => v.max_length = text.parse().ok(),
                    b"pattern" => v.pattern = Some(text),
                    b"check" => v.check = Some(text),
                    b"message" => v.check_message = Some(text),
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) if e.name().as_ref() == b"validation" => break,
            Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }

    Ok((required, v))
}

// ---------------------------------------------------------------------------
// <options>
// ---------------------------------------------------------------------------

fn parse_options(reader: &mut Reader<&[u8]>, source: &str) -> LoadResult<Vec<SelectOption>> {
    let mut options = Vec::new();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) if e.name().as_ref() == b"option" => {
                let mut value = String::new();
                for attr in e.attributes().flatten() {
                    if attr.key.as_ref() == b"value" {
                        value = attr
                            .normalized_value(XmlVersion::Implicit1_0)
                            .map_err(|e| xml_err(source, &e.to_string()))?
                            .to_string();
                    }
                }
                let label = read_text(reader, source)?;
                options.push(SelectOption { value, label });
            }
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }
    Ok(options)
}

// ---------------------------------------------------------------------------
// <in-table>
// ---------------------------------------------------------------------------

fn parse_in_table(
    reader: &mut Reader<&[u8]>,
    attrs: Attributes<'_>,
    source: &str,
) -> LoadResult<InTableConfig> {
    let mut table = None;
    let mut url = None;
    let mut key = String::new();
    let mut display = String::new();

    for attr in attrs.flatten() {
        let k = attr.key.as_ref().to_vec();
        let v = attr
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|e| xml_err(source, &e.to_string()))?
            .to_string();
        match k.as_slice() {
            b"table" => table = Some(v),
            b"url" => url = Some(v),
            b"key" => key = v,
            b"display" => display = v,
            _ => {}
        }
    }

    let mut copies = Vec::new();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(ref e)) if e.name().as_ref() == b"copy" => {
                let mut from = String::new();
                let mut to = String::new();
                for attr in e.attributes().flatten() {
                    let k = attr.key.as_ref().to_vec();
                    let v = attr
                        .normalized_value(XmlVersion::Implicit1_0)
                        .map_err(|e| xml_err(source, &e.to_string()))?
                        .to_string();
                    match k.as_slice() {
                        b"from" => from = v,
                        b"to" => to = v,
                        _ => {}
                    }
                }
                copies.push(FieldCopy { from, to });
            }
            Ok(Event::Start(ref e)) => skip_element(reader, e, source)?,
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }

    Ok(InTableConfig {
        table,
        url,
        key,
        display,
        copies,
    })
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Lee el contenido de texto de un elemento hasta su </tag>, desescapado y recortado.
///
/// quick-xml emite `a &amp; b` como Text("a "), GeneralRef("amp"), Text(" b"):
/// se rearma el texto crudo y se desescapa entero, con la misma semántica que
/// `BytesText::unescape` (predefinidas y numéricas; una entidad desconocida es error).
fn read_text(reader: &mut Reader<&[u8]>, source: &str) -> LoadResult<String> {
    let mut raw = String::new();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(ref e)) => {
                raw.push_str(&e.decode().map_err(|e| xml_err(source, &e.to_string()))?);
            }
            Ok(Event::GeneralRef(ref e)) => {
                raw.push('&');
                raw.push_str(&e.decode().map_err(|e| xml_err(source, &e.to_string()))?);
                raw.push(';');
            }
            Ok(Event::End(_)) | Ok(Event::Eof) => break,
            Err(e) => return Err(xml_err(source, &e.to_string())),
            _ => {}
        }
    }
    let text = quick_xml::escape::unescape(&raw).map_err(|e| xml_err(source, &e.to_string()))?;
    Ok(text.trim_matches(is_xml_whitespace).to_string())
}

/// Espacio en blanco según XML (lo que recortaba `trim_text`), no el de Unicode.
fn is_xml_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

/// Salta un elemento completo con todos sus hijos hasta el </tag> correspondiente
fn skip_element(
    reader: &mut Reader<&[u8]>,
    e: &quick_xml::events::BytesStart<'_>,
    source: &str,
) -> LoadResult<()> {
    let end = e.to_end().into_owned();
    reader
        .read_to_end_into(end.name(), &mut Vec::new())
        .map_err(|e| xml_err(source, &e.to_string()))?;
    Ok(())
}

/// Mapea el atributo type="" de nilix al enum FieldType
fn parse_nilix_field_type(type_str: &str) -> FieldType {
    match type_str.to_lowercase().as_str() {
        "text" => FieldType::Text,
        "number" => FieldType::Number,
        "int" | "integer" => FieldType::Int,
        "float" => FieldType::Float,
        "bool" | "boolean" | "checkbox" => FieldType::Boolean,
        "date" => FieldType::Date,
        "datetime" | "timestamp" => FieldType::DateTime,
        "email" => FieldType::Email,
        "password" => FieldType::Password,
        "textarea" => FieldType::TextArea { rows: 5 },
        "select" => FieldType::Select {
            options: Vec::new(),
        },
        _ => FieldType::Text,
    }
}

fn xml_err(source: &str, msg: &str) -> LoadError {
    LoadError::ParseError(source.to_string(), msg.to_string())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const LOGIN_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<form title="Iniciar Sesión" action="/api/auth/login">
    <layout>
        <field id="usuario" label="Usuario" type="text" size="20">
            <validation><required>true</required></validation>
        </field>
        <field id="password" label="Contraseña" type="password" size="20">
            <validation><required>true</required></validation>
        </field>
    </layout>
</form>"#;

    const CLIENTES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<form id="clientes" title="Tabla de Clientes" database="app" table="clientes" handler="none">
    <form-attributes>
        <window border="single"/>
        <confirm>delete</confirm>
        <display-status>true</display-status>
        <messages>
            <message id="HELP_CLIENO">Número de cliente</message>
        </messages>
    </form-attributes>
    <layout>
        <container type="horizontal">
            <field id="clieno" label="N° Cliente" type="number" keyField="true" size="5" help="HELP_CLIENO">
                <validation><min>1</min></validation>
            </field>
            <field id="activo" label="Activo" type="checkbox" default="true"/>
        </container>
        <field id="nombre" label="Nombre" type="text" size="40">
            <validation><required>true</required></validation>
        </field>
        <field id="prov" label="Prov" type="select" size="2">
            <options>
                <option value="C">CABA</option>
                <option value="B">Buenos Aires</option>
            </options>
        </field>
    </layout>
</form>"#;

    #[test]
    fn test_parse_login_xml() {
        let form = load_from_xml(LOGIN_XML, "login.xml").unwrap();
        assert_eq!(form.title, "Iniciar Sesión");
        assert_eq!(form.endpoint, Some("/api/auth/login".to_string()));
        assert!(form.fields.contains_key("usuario"));
        assert!(form.fields.contains_key("password"));
        assert!(form.fields["usuario"].required);
    }

    #[test]
    fn test_parse_clientes_xml() {
        let form = load_from_xml(CLIENTES_XML, "clientes.xml").unwrap();
        assert_eq!(form.id, Some("clientes".to_string()));
        assert_eq!(form.schema, Some("app".to_string()));
        assert_eq!(form.table, Some("clientes".to_string()));
        assert_eq!(form.confirm, Some("delete".to_string()));
        assert!(form.display_status);

        let messages = form.messages.as_ref().unwrap();
        assert_eq!(messages.get("HELP_CLIENO").unwrap(), "Número de cliente");

        let clieno = &form.fields["clieno"];
        assert!(clieno.key_field);
        assert_eq!(clieno.help_ref, Some("HELP_CLIENO".to_string()));
        assert!(matches!(clieno.field_type, FieldType::Number));

        let nombre = &form.fields["nombre"];
        assert!(nombre.required);

        let prov = &form.fields["prov"];
        if let FieldType::Select { options } = &prov.field_type {
            assert_eq!(options.len(), 2);
            assert_eq!(options[0].value, "C");
            assert_eq!(options[0].label, "CABA");
        } else {
            panic!("prov debería ser Select");
        }
    }

    #[test]
    fn test_layout_nodes_order() {
        let form = load_from_xml(CLIENTES_XML, "clientes.xml").unwrap();
        // El primer nodo debe ser un container horizontal
        assert!(matches!(form.layout_nodes[0], LayoutNode::Container(_)));
        // El segundo nodo es el campo "nombre"
        assert!(matches!(&form.layout_nodes[1], LayoutNode::Field(id) if id == "nombre"));
    }

    #[test]
    fn test_parse_error_no_form_tag() {
        let result = load_from_xml("<root><field/></root>", "bad.xml");
        assert!(result.is_err());
    }

    const ENTITIES_XML: &str = r#"<form title="t">
    <form-attributes>
        <confirm>a &amp; b</confirm>
        <messages>
            <message id="M">x &lt; y &gt; z &#65;</message>
        </messages>
    </form-attributes>
    <layout>
        <field id="op" label="Op" type="select">
            <validation><pattern>^&lt;\d+&gt;$</pattern><message>usá &amp; no &quot;y&quot;</message></validation>
            <options><option value="lt">menor &lt; mayor</option></options>
        </field>
    </layout>
</form>"#;

    #[test]
    fn test_text_entities_are_unescaped() {
        let form = load_from_xml(ENTITIES_XML, "entities.xml").unwrap();
        assert_eq!(form.confirm.as_deref(), Some("a & b"));
        assert_eq!(form.messages.unwrap()["M"], "x < y > z A");

        let field = &form.fields["op"];
        let v = field.validations.as_ref().unwrap();
        assert_eq!(v.pattern.as_deref(), Some(r"^<\d+>$"));
        assert_eq!(v.check_message.as_deref(), Some(r#"usá & no "y""#));
        match &field.field_type {
            FieldType::Select { options } => assert_eq!(options[0].label, "menor < mayor"),
            other => panic!("se esperaba select, llegó {other:?}"),
        }
    }

    #[test]
    fn test_text_values_are_trimmed() {
        let xml = "<form>\n  <form-attributes>\n    <confirm>\n      borrar &amp; salir\n    </confirm>\n  </form-attributes>\n</form>";
        let form = load_from_xml(xml, "trim.xml").unwrap();
        assert_eq!(form.confirm.as_deref(), Some("borrar & salir"));
    }

    #[test]
    fn test_unknown_text_entity_is_an_error() {
        let xml =
            r#"<form><form-attributes><confirm>a &nope; b</confirm></form-attributes></form>"#;
        let err = load_from_xml(xml, "unknown.xml").unwrap_err();
        assert!(err.to_string().contains("nope"), "{err}");
    }
}
