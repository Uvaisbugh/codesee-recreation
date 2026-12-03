use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Parser};

pub const EXTRACTOR_ID: &str = "ts_js_tree_sitter";
pub const EXTRACTOR_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedSymbol {
    pub name: String,
    pub qualified_name: String,
    pub kind: String,
    pub start_line: u32,
    pub start_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub signature: Option<String>,
    pub visibility: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ImportKind {
    StaticImport,
    ReExport,
    Require,
    DynamicImport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedImport {
    pub specifier: String,
    pub kind: ImportKind,
    pub start_line: u32,
    pub end_line: u32,
    pub is_dynamic: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum HeritageKind {
    Extends,
    Implements,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedHeritage {
    pub child_name: String,
    pub parent_name: String,
    pub kind: HeritageKind,
    pub start_line: u32,
    pub end_line: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedFileResult {
    pub parse_status: String,
    pub symbols: Vec<ExtractedSymbol>,
    pub imports: Vec<ExtractedImport>,
    pub heritage: Vec<ExtractedHeritage>,
}

pub fn supports_language(language: &str) -> bool {
    matches!(language, "typescript" | "tsx" | "javascript" | "jsx")
}

pub fn parse_ts_js(language: &str, source: &str) -> ParsedFileResult {
    if !supports_language(language) {
        return ParsedFileResult {
            parse_status: "unsupported".to_string(),
            symbols: Vec::new(),
            imports: Vec::new(),
            heritage: Vec::new(),
        };
    }

    let mut parser = Parser::new();
    let ts_lang = match language {
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        _ => tree_sitter_javascript::LANGUAGE.into(),
    };

    if parser.set_language(&ts_lang).is_err() {
        return ParsedFileResult {
            parse_status: "error".to_string(),
            symbols: Vec::new(),
            imports: Vec::new(),
            heritage: Vec::new(),
        };
    }

    let Some(tree) = parser.parse(source, None) else {
        return ParsedFileResult {
            parse_status: "error".to_string(),
            symbols: Vec::new(),
            imports: Vec::new(),
            heritage: Vec::new(),
        };
    };

    let root = tree.root_node();
    let parse_status = if root.has_error() { "partial" } else { "ok" }.to_string();

    let mut symbols = Vec::new();
    let mut imports = Vec::new();
    let mut heritage = Vec::new();
    let bytes = source.as_bytes();

    visit_node(
        root,
        bytes,
        None,
        false,
        &mut symbols,
        &mut imports,
        &mut heritage,
    );

    ParsedFileResult {
        parse_status,
        symbols,
        imports,
        heritage,
    }
}

fn node_text<'a>(node: Node<'a>, src: &'a [u8]) -> &'a str {
    node.utf8_text(src).unwrap_or("")
}

fn unquote(raw: &str) -> String {
    let trimmed = raw.trim();
    if (trimmed.starts_with('"') && trimmed.ends_with('"'))
        || (trimmed.starts_with('\'') && trimmed.ends_with('\''))
        || (trimmed.starts_with('`') && trimmed.ends_with('`'))
    {
        if trimmed.len() >= 2 {
            return trimmed[1..trimmed.len() - 1].to_string();
        }
    }
    trimmed.to_string()
}

fn line_range(node: Node<'_>) -> (u32, u32, u32, u32) {
    let start = node.start_position();
    let end = node.end_position();
    (
        start.row as u32 + 1,
        start.column as u32 + 1,
        end.row as u32 + 1,
        end.column as u32 + 1,
    )
}

fn first_line_signature(node: Node<'_>, src: &[u8]) -> Option<String> {
    let text = node_text(node, src);
    let line = text.lines().next()?.trim();
    if line.is_empty() {
        None
    } else {
        Some(line.chars().take(140).collect())
    }
}

fn visit_node(
    node: Node<'_>,
    src: &[u8],
    class_ctx: Option<&str>,
    is_exported: bool,
    symbols: &mut Vec<ExtractedSymbol>,
    imports: &mut Vec<ExtractedImport>,
    heritage: &mut Vec<ExtractedHeritage>,
) {
    let kind = node.kind();

    match kind {
        "export_statement" => {
            // Check for re-exports: `export { a } from './b'` or `export * from './b'`
            if let Some(source_node) = node.child_by_field_name("source") {
                let spec = unquote(node_text(source_node, src));
                if !spec.is_empty() {
                    let (sl, _, el, _) = line_range(node);
                    imports.push(ExtractedImport {
                        specifier: spec,
                        kind: ImportKind::ReExport,
                        start_line: sl,
                        end_line: el,
                        is_dynamic: false,
                    });
                }
            }
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                visit_node(child, src, class_ctx, true, symbols, imports, heritage);
            }
            return;
        }
        "import_statement" => {
            if let Some(source_node) = node.child_by_field_name("source") {
                let spec = unquote(node_text(source_node, src));
                if !spec.is_empty() {
                    let (sl, _, el, _) = line_range(node);
                    imports.push(ExtractedImport {
                        specifier: spec,
                        kind: ImportKind::StaticImport,
                        start_line: sl,
                        end_line: el,
                        is_dynamic: false,
                    });
                }
            }
            return;
        }
        "call_expression" => {
            if let Some(func) = node.child_by_field_name("function") {
                let fn_name = node_text(func, src).trim();
                if fn_name == "require" || fn_name == "import" {
                    if let Some(args) = node.child_by_field_name("arguments") {
                        let mut cursor = args.walk();
                        let first_arg = args.named_children(&mut cursor).next();
                        let (sl, _, el, _) = line_range(node);
                        if let Some(arg) = first_arg {
                            if arg.kind() == "string" {
                                let spec = unquote(node_text(arg, src));
                                if !spec.is_empty() {
                                    imports.push(ExtractedImport {
                                        specifier: spec,
                                        kind: if fn_name == "require" {
                                            ImportKind::Require
                                        } else {
                                            ImportKind::DynamicImport
                                        },
                                        start_line: sl,
                                        end_line: el,
                                        is_dynamic: fn_name == "import",
                                    });
                                }
                            } else if fn_name == "import" {
                                // Dynamic import with non-literal expression (ambiguous)
                                imports.push(ExtractedImport {
                                    specifier: format!("<dynamic:{}>", node_text(arg, src).trim()),
                                    kind: ImportKind::DynamicImport,
                                    start_line: sl,
                                    end_line: el,
                                    is_dynamic: true,
                                });
                            }
                        }
                    }
                }
            }
        }
        "function_declaration" | "generator_function_declaration" => {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = node_text(name_node, src).trim().to_string();
                if !name.is_empty() {
                    let (sl, sc, el, ec) = line_range(node);
                    symbols.push(ExtractedSymbol {
                        qualified_name: name.clone(),
                        name,
                        kind: "function".to_string(),
                        start_line: sl,
                        start_column: sc,
                        end_line: el,
                        end_column: ec,
                        signature: first_line_signature(node, src),
                        visibility: if is_exported { "exported" } else { "private" }.to_string(),
                    });
                }
            }
        }
        "class_declaration" => {
            if let Some(name_node) = node.child_by_field_name("name") {
                let class_name = node_text(name_node, src).trim().to_string();
                if !class_name.is_empty() {
                    let (sl, sc, el, ec) = line_range(node);
                    symbols.push(ExtractedSymbol {
                        qualified_name: class_name.clone(),
                        name: class_name.clone(),
                        kind: "class".to_string(),
                        start_line: sl,
                        start_column: sc,
                        end_line: el,
                        end_column: ec,
                        signature: first_line_signature(node, src),
                        visibility: if is_exported { "exported" } else { "private" }.to_string(),
                    });

                    extract_heritage(node, src, &class_name, heritage);

                    if let Some(body) = node.child_by_field_name("body") {
                        let mut cursor = body.walk();
                        for child in body.children(&mut cursor) {
                            visit_node(
                                child,
                                src,
                                Some(&class_name),
                                false,
                                symbols,
                                imports,
                                heritage,
                            );
                        }
                    }
                    return;
                }
            }
        }
        "method_definition" => {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = node_text(name_node, src).trim().to_string();
                if !name.is_empty() {
                    let qualified_name = match class_ctx {
                        Some(cls) => format!("{cls}.{name}"),
                        None => name.clone(),
                    };
                    let (sl, sc, el, ec) = line_range(node);
                    symbols.push(ExtractedSymbol {
                        name,
                        qualified_name,
                        kind: "method".to_string(),
                        start_line: sl,
                        start_column: sc,
                        end_line: el,
                        end_column: ec,
                        signature: first_line_signature(node, src),
                        visibility: "public".to_string(),
                    });
                }
            }
        }
        "interface_declaration" => {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = node_text(name_node, src).trim().to_string();
                if !name.is_empty() {
                    let (sl, sc, el, ec) = line_range(node);
                    symbols.push(ExtractedSymbol {
                        qualified_name: name.clone(),
                        name: name.clone(),
                        kind: "interface".to_string(),
                        start_line: sl,
                        start_column: sc,
                        end_line: el,
                        end_column: ec,
                        signature: first_line_signature(node, src),
                        visibility: if is_exported { "exported" } else { "private" }.to_string(),
                    });
                    extract_heritage(node, src, &name, heritage);
                }
            }
        }
        "type_alias_declaration" => {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = node_text(name_node, src).trim().to_string();
                if !name.is_empty() {
                    let (sl, sc, el, ec) = line_range(node);
                    symbols.push(ExtractedSymbol {
                        qualified_name: name.clone(),
                        name,
                        kind: "type".to_string(),
                        start_line: sl,
                        start_column: sc,
                        end_line: el,
                        end_column: ec,
                        signature: first_line_signature(node, src),
                        visibility: if is_exported { "exported" } else { "private" }.to_string(),
                    });
                }
            }
        }
        "enum_declaration" => {
            if let Some(name_node) = node.child_by_field_name("name") {
                let name = node_text(name_node, src).trim().to_string();
                if !name.is_empty() {
                    let (sl, sc, el, ec) = line_range(node);
                    symbols.push(ExtractedSymbol {
                        qualified_name: name.clone(),
                        name,
                        kind: "enum".to_string(),
                        start_line: sl,
                        start_column: sc,
                        end_line: el,
                        end_column: ec,
                        signature: first_line_signature(node, src),
                        visibility: if is_exported { "exported" } else { "private" }.to_string(),
                    });
                }
            }
        }
        "lexical_declaration" | "variable_declaration" if class_ctx.is_none() => {
            let mut cursor = node.walk();
            for child in node.children(&mut cursor) {
                if child.kind() == "variable_declarator" {
                    if let Some(name_node) = child.child_by_field_name("name") {
                        if name_node.kind() == "identifier" {
                            let is_fn_val = child
                                .child_by_field_name("value")
                                .map(|v| matches!(v.kind(), "arrow_function" | "function_expression"))
                                .unwrap_or(false);
                            if is_exported || is_fn_val {
                                let name = node_text(name_node, src).trim().to_string();
                                if !name.is_empty() {
                                    let (sl, sc, el, ec) = line_range(child);
                                    symbols.push(ExtractedSymbol {
                                        qualified_name: name.clone(),
                                        name,
                                        kind: if is_fn_val { "function" } else { "variable" }
                                            .to_string(),
                                        start_line: sl,
                                        start_column: sc,
                                        end_line: el,
                                        end_column: ec,
                                        signature: first_line_signature(node, src),
                                        visibility: if is_exported { "exported" } else { "private" }
                                            .to_string(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        visit_node(
            child,
            src,
            class_ctx,
            false,
            symbols,
            imports,
            heritage,
        );
    }
}

fn extract_heritage(
    node: Node<'_>,
    src: &[u8],
    child_name: &str,
    heritage: &mut Vec<ExtractedHeritage>,
) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "class_heritage" {
            let mut hcursor = child.walk();
            for clause in child.children(&mut hcursor) {
                match clause.kind() {
                    "extends_clause" => {
                        collect_clause_types(clause, src, child_name, HeritageKind::Extends, heritage);
                    }
                    "implements_clause" => {
                        collect_clause_types(clause, src, child_name, HeritageKind::Implements, heritage);
                    }
                    _ => {}
                }
            }
        } else if child.kind() == "extends_type_clause" {
            collect_clause_types(child, src, child_name, HeritageKind::Extends, heritage);
        }
    }
}

fn collect_clause_types(
    clause: Node<'_>,
    src: &[u8],
    child_name: &str,
    kind: HeritageKind,
    heritage: &mut Vec<ExtractedHeritage>,
) {
    let (sl, _, el, _) = line_range(clause);
    let mut cursor = clause.walk();
    for item in clause.named_children(&mut cursor) {
        let raw = node_text(item, src).trim();
        let base_name = raw.split('<').next().unwrap_or(raw).trim();
        if !base_name.is_empty() {
            heritage.push(ExtractedHeritage {
                child_name: child_name.to_string(),
                parent_name: base_name.to_string(),
                kind: kind.clone(),
                start_line: sl,
                end_line: el,
            });
        }
    }
}
