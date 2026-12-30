//! Turns the SVG of an item into markup that is safe to put inside the app.
//! It rebuilds the drawing from the parsed tree, so only what is listed here survives.

use roxmltree::{Document, Node};

use crate::item::ItemError;

const SVG: &str = "http://www.w3.org/2000/svg";
const MAX_BYTES: usize = 64 * 1024;
const MAX_DEPTH: usize = 16;
const SHAPES: [&str; 8] = [
    "g", "path", "circle", "ellipse", "rect", "line", "polyline", "polygon",
];
/// Left by drawing programs and harmless to leave out.
const SKIPPED: [&str; 3] = ["title", "desc", "metadata"];
/// Any other attribute is dropped.
/// The properties that a `style` may set.
const PAINT: [&str; 10] = [
    "fill",
    "fill-rule",
    "fill-opacity",
    "opacity",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-dasharray",
    "stroke-opacity",
];
const ATTRIBUTES: [&str; 27] = [
    "d",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "width",
    "height",
    "points",
    "transform",
    "style",
    "fill",
    "fill-rule",
    "fill-opacity",
    "opacity",
    "stroke",
    "stroke-width",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-dasharray",
    "stroke-opacity",
];
/// The classes of the cat art that an item can use. The lights show only on a tap or a click.
const CLASSES: [&str; 5] = [
    "outline",
    "light-left",
    "light-right",
    // The muzzle of a breed, with the mouth that stays visible on it.
    "muzzle",
    "muzzle-line",
];

/// The inside of the `<svg>` of `source`.
pub(crate) fn sanitize(source: &str) -> Result<String, ItemError> {
    if source.len() > MAX_BYTES {
        return Err(ItemError("desenho maior que 64 KB".into()));
    }
    // The parser refuses a DOCTYPE, and with it the entity tricks.
    let document =
        Document::parse(source).map_err(|error| ItemError(format!("SVG inválido: {error}")))?;
    let root = document.root_element();
    if root.tag_name().name() != "svg" {
        return Err(ItemError("o arquivo não é um SVG".into()));
    }
    let mut markup = String::new();
    write_children(root, 1, &mut markup)?;
    Ok(markup)
}

fn write_children(
    parent: Node<'_, '_>,
    depth: usize,
    markup: &mut String,
) -> Result<(), ItemError> {
    for node in parent.children().filter(Node::is_element) {
        write_element(node, depth, markup)?;
    }
    Ok(())
}

fn write_element(node: Node<'_, '_>, depth: usize, markup: &mut String) -> Result<(), ItemError> {
    let name = node.tag_name().name();
    let foreign = node
        .tag_name()
        .namespace()
        .is_some_and(|space| space != SVG);
    let empty_definitions = name == "defs" && node.first_element_child().is_none();
    if foreign || empty_definitions || SKIPPED.contains(&name) {
        return Ok(());
    }
    if !SHAPES.contains(&name) {
        return Err(ItemError(format!("elemento não permitido: <{name}>")));
    }
    if depth > MAX_DEPTH {
        return Err(ItemError("grupos demais, um dentro do outro".into()));
    }
    markup.push('<');
    markup.push_str(name);
    write_attributes(node, markup)?;
    if node.first_element_child().is_none() {
        markup.push_str("/>");
        return Ok(());
    }
    markup.push('>');
    write_children(node, depth + 1, markup)?;
    markup.push_str(&format!("</{name}>"));
    Ok(())
}

fn write_attributes(node: Node<'_, '_>, markup: &mut String) -> Result<(), ItemError> {
    for attribute in node.attributes().filter(|one| one.namespace().is_none()) {
        let (name, value) = (attribute.name(), attribute.value());
        if name == "class" {
            let kept: Vec<&str> = value
                .split_whitespace()
                .filter(|class| CLASSES.contains(class))
                .collect();
            if !kept.is_empty() {
                markup.push_str(&format!(r#" class="{}""#, kept.join(" ")));
            }
        }
        if !ATTRIBUTES.contains(&name) {
            continue;
        }
        if !is_plain_value(value) {
            return Err(ItemError(format!("valor não permitido em {name}")));
        }
        if name == "style" {
            markup.push_str(&format!(r#" style="{}""#, paint_only(value)));
            continue;
        }
        markup.push_str(&format!(r#" {name}="{value}""#));
    }
    Ok(())
}

/// The declarations of a `style` that only paint. Editors write many others.
fn paint_only(style: &str) -> String {
    style
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
        .map(|(property, value)| (property.trim().to_ascii_lowercase(), value.trim()))
        .filter(|(property, _)| PAINT.contains(&property.as_str()))
        .map(|(property, value)| format!("{property}: {value}"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Numbers, colours and functions such as `var(--main)`. Without quotes, slashes or
/// backslashes there is no way to end the attribute, comment or escape a CSS word.
fn is_plain_value(value: &str) -> bool {
    let plain = |byte: u8| {
        byte.is_ascii_alphanumeric() || byte.is_ascii_whitespace() || b"#.,%-+():;".contains(&byte)
    };
    value.bytes().all(plain) && !value.to_ascii_lowercase().contains("url(")
}
