use crate::tools::document::{RagError, canon_ir::{ CanonDoc, Location }};
use std::io::Error;
use super::canon_ir::{ CanonBlock, CanonContent, CanonBlockKind };
use pulldown_cmark::{
    Event,
    Options,
    Parser,
    TextMergeStream,
    Tag,
    TagEnd,
    HeadingLevel,
    CodeBlockKind,
};

enum ContainerKind {
    Item,
    DefinitionTerm,
    DefinitionDetail,
    BlockQuote,
    TableRow,
    FootnoteDefinition(String),
}

pub fn extract_canon_doc(file_name: &str) -> Result<CanonDoc, RagError> {
    let markdown = std::fs::read_to_string(file_name).map_err(|_| RagError::FileNotFound)?;
    let canon_doc = convert_canon(&markdown).map_err(|_| RagError::ConversionFailure)?;
    Ok(canon_doc)
}

fn convert_canon(markdown: &str) -> Result<CanonDoc, Error> {
    let mut stack: Vec<Vec<CanonBlockKind>> = vec![Vec::new()];
    let mut containers: Vec<ContainerKind> = Vec::new();

    let options =
        Options::ENABLE_TABLES |
        Options::ENABLE_FOOTNOTES |
        Options::ENABLE_STRIKETHROUGH |
        Options::ENABLE_TASKLISTS |
        Options::ENABLE_DEFINITION_LIST;
    let iterator = TextMergeStream::new(Parser::new_ext(markdown, options));

    for event in iterator {
        match event {
            Event::Start(t) => match_start(t, &mut stack, &mut containers),
            Event::End(t) => match_end(t, &mut stack, &mut containers),

            Event::Text(t) => append_current(&mut stack, &t),
            Event::Code(code) => append_current(&mut stack, &code),
            Event::InlineMath(t) => append_current(&mut stack, &t),
            Event::DisplayMath(t) => append_current(&mut stack, &t),
            Event::Html(t) => append_current(&mut stack, &t),
            Event::InlineHtml(t) => append_current(&mut stack, &t),
            Event::FootnoteReference(label) => {
                append_current(&mut stack, &format!("[^{label}]"));
            }
            Event::SoftBreak => append_current(&mut stack, " "),
            Event::HardBreak => append_current(&mut stack, "\n"),
            Event::Rule => push_builder(&mut stack, CanonBlockKind::ThematicBreak),
            Event::TaskListMarker(checked) => {
                append_current(&mut stack, if checked { "[x] " } else { "[ ] " });
            }
        }
    }

    debug_assert!(containers.is_empty(), "unbalanced containers left open");
    debug_assert_eq!(stack.len(), 1, "unbalanced start/end tags left the stack nested");

    Ok(CanonDoc::new(build_content(stack.pop().unwrap_or_default())))
}

fn push_builder(stack: &mut [Vec<CanonBlockKind>], builder: CanonBlockKind) {
    stack.last_mut().expect("stack always has at least one level").push(builder);
}

fn push_level(stack: &mut Vec<Vec<CanonBlockKind>>) {
    stack.push(Vec::new());
}

fn pop_level(stack: &mut Vec<Vec<CanonBlockKind>>) -> Vec<CanonBlockKind> {
    stack.pop().expect("push_level/pop_level must stay balanced")
}

fn build_content(block_kinds: Vec<CanonBlockKind>) -> CanonContent {
    CanonContent::new(
        block_kinds
            .into_iter()
            .map(|kind| CanonBlock::from_block_kind(kind, Location::new()))
            .collect()
    )
}

fn append_current(stack: &mut [Vec<CanonBlockKind>], s: &str) {
    if let Some(level) = stack.last_mut() {
        if level.is_empty() {
            level.push(CanonBlockKind::Paragraph { text: String::new() });
        }
        if let Some(builder) = level.last_mut() {
            append_text(builder, s);
        }
    }
}

fn append_text(builder: &mut CanonBlockKind, s: &str) {
    match builder {
        | CanonBlockKind::Paragraph { text }
        | CanonBlockKind::Heading { text, .. }
        | CanonBlockKind::CodeBlock { text, .. }
        | CanonBlockKind::Raw { text, .. } => text.push_str(s),
        CanonBlockKind::Image { caption, .. } =>
            match caption {
                Some(c) => c.push_str(s),
                None => {
                    *caption = Some(s.to_string());
                }
            }
        _ => {}
    }
}

fn current_builder(stack: &mut [Vec<CanonBlockKind>]) -> Option<&mut CanonBlockKind> {
    stack.last_mut()?.last_mut()
}

fn convert_heading_level(lvl: HeadingLevel) -> u8 {
    match lvl {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn match_start(t: Tag, stack: &mut Vec<Vec<CanonBlockKind>>, containers: &mut Vec<ContainerKind>) {
    match t {
        Tag::Paragraph => { push_builder(stack, CanonBlockKind::Paragraph { text: String::new() }) }

        Tag::Heading { level, .. } =>
            push_builder(stack, CanonBlockKind::Heading {
                level: convert_heading_level(level),
                text: String::new(),
            }),

        Tag::BlockQuote(_kind) => {
            containers.push(ContainerKind::BlockQuote);
            push_level(stack);
        }

        Tag::CodeBlock(code_block_kind) =>
            push_builder(stack, CanonBlockKind::CodeBlock {
                text: String::new(),
                lang: match code_block_kind {
                    CodeBlockKind::Indented => None,
                    CodeBlockKind::Fenced(lang) => {
                        if lang.is_empty() { None } else { Some(lang.into_string()) }
                    }
                },
            }),

        Tag::HtmlBlock =>
            push_builder(stack, CanonBlockKind::Raw {
                src_format: "html".to_string(),
                text: String::new(),
            }),

        Tag::List(order) =>
            push_builder(stack, CanonBlockKind::List {
                ordered: order.is_some(),
                items: Vec::new(),
            }),

        Tag::Item => {
            containers.push(ContainerKind::Item);
            push_level(stack);
        }

        Tag::DefinitionList =>
            push_builder(stack, CanonBlockKind::List { ordered: false, items: Vec::new() }),

        Tag::DefinitionListTitle => {
            containers.push(ContainerKind::DefinitionTerm);
            push_level(stack);
        }
        Tag::DefinitionListDefinition => {
            containers.push(ContainerKind::DefinitionDetail);
            push_level(stack);
        }

        Tag::Table(_alignments) => {
            push_builder(stack, CanonBlockKind::Table { rows: Vec::new() })
        }

        Tag::TableHead | Tag::TableRow => {
            containers.push(ContainerKind::TableRow);
            push_level(stack);
        }

        Tag::TableCell => { push_builder(stack, CanonBlockKind::Paragraph { text: String::new() }) }

        Tag::Link { .. } => {}

        Tag::Image { dest_url, .. } => {
            if let Some(level) = stack.last_mut() {
                if
                    matches!(level.last(), Some(CanonBlockKind::Paragraph { text }) if text.is_empty())
                {
                    level.pop();
                }
            }
            push_builder(stack, CanonBlockKind::Image {
                src: if dest_url.is_empty() {
                    None
                } else {
                    Some(dest_url.into_string())
                },
                caption: None,
                ocr_text: None,
            });
        }

        Tag::FootnoteDefinition(label) => {
            containers.push(ContainerKind::FootnoteDefinition(label.into_string()));
            push_level(stack);
        }

        Tag::MetadataBlock(_kind) =>
            push_builder(stack, CanonBlockKind::Raw {
                src_format: "metadata".to_string(),
                text: String::new(),
            }),

        Tag::Emphasis | Tag::Strong | Tag::Strikethrough | Tag::Superscript | Tag::Subscript => {}
    }
}

fn match_end(t: TagEnd, stack: &mut Vec<Vec<CanonBlockKind>>, containers: &mut Vec<ContainerKind>) {
    match t {
        | TagEnd::Paragraph
        | TagEnd::Heading(_)
        | TagEnd::CodeBlock
        | TagEnd::HtmlBlock
        | TagEnd::List(_)
        | TagEnd::Table
        | TagEnd::DefinitionList
        | TagEnd::Image
        | TagEnd::Link
        | TagEnd::MetadataBlock(_)
        | TagEnd::Emphasis
        | TagEnd::Strong
        | TagEnd::Strikethrough
        | TagEnd::Superscript
        | TagEnd::Subscript => {}

        TagEnd::TableCell => {}

        TagEnd::Item => {
            let content = build_content(pop_level(stack));
            containers.pop();
            attach_to_list(stack, content);
        }

        TagEnd::DefinitionListTitle | TagEnd::DefinitionListDefinition => {
            let content = build_content(pop_level(stack));
            containers.pop();
            attach_to_list(stack, content);
        }

        TagEnd::BlockQuote(_kind) => {
            let content = build_content(pop_level(stack));
            containers.pop();
            push_builder(stack, CanonBlockKind::Note { content });
        }

        TagEnd::FootnoteDefinition => {
            let content = build_content(pop_level(stack));
            let title = match containers.pop() {
                Some(ContainerKind::FootnoteDefinition(label)) => Some(label),
                _ => None,
            };
            push_builder(stack, CanonBlockKind::Section { title, content });
        }

        TagEnd::TableHead | TagEnd::TableRow => {
            let cell_builders = pop_level(stack);
            containers.pop();
            let cells = cell_builders
                .into_iter()
                .map(|b| CanonContent::new(vec![CanonBlock::from_block_kind(b, Location::new())]))
                .collect::<Vec<_>>();
            if let Some(CanonBlockKind::Table { rows }) = current_builder(stack) {
                rows.push(cells);
            }
        }
    }
}

fn attach_to_list(stack: &mut [Vec<CanonBlockKind>], content: CanonContent) {
    if let Some(CanonBlockKind::List { items, .. }) = current_builder(stack) {
        items.push(content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_conversion_canon() -> Result<(), Error> {
        let file_path = r"C:\Users\a\Downloads\edge_cases_and_nested_structures_test.md";
        let markdown = std::fs::read_to_string(file_path)?;
        let canon_doc = convert_canon(&markdown).unwrap();
        let json = serde_json::to_string_pretty(&canon_doc).unwrap();
        std::fs::write("canon_ir.json", json)?;

        Ok(())
    }
}
