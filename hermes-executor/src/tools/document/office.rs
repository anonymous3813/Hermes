use std::io::{ Error, ErrorKind };
use blake3::{ Hash, Hasher };
use office_oxide::{ Document, DocumentIR, OfficeError };
use office_oxide::ir::{ Element, InlineContent, List, Section, Table };
use super::canon_ir::*;

pub fn extract_office_file(file_name: &str) -> Result<String, Error> {
    let doc = Document::open(file_name).map_err(|_|
        Error::new(ErrorKind::InvalidData, "Could not extract data from file")
    )?;

    Ok(doc.to_markdown())
}

pub fn extract_office_file_ir(file_name: &str) -> Result<DocumentIR, Error> {
    let doc = Document::open(file_name).map_err(|_|
        Error::new(ErrorKind::InvalidData, "Could not extract data from file")
    )?;

    Ok(doc.to_ir())
}

fn chunk_markdown(markdown: &str) -> Vec<String> {
    let mut chunks: Vec<String> = Vec::new();

    println!("{}", markdown.split("\n").count());

    for line in markdown.lines() {
        if !line.is_empty() {
            chunks.push(line.to_string());
        }
    }
    chunks
}

impl From<&Element> for CanonBlock {
    fn from(elem: &Element) -> Self {
        todo!()
    }
}

fn convert_canon(ir: DocumentIR) -> CanonDoc {
    let mut content = CanonContent::default();
    for section in ir.sections {
        content.blocks.push(
            CanonBlock::new_section(
                section.title,
                convert_elems_canon(&section.elements),
                Location::default()
            )
        );
    }

    CanonDoc {
        content,
    }
}

fn convert_elems_canon(elements: &[Element]) -> CanonContent {
    let mut output: Vec<CanonBlockKind> = Vec::new();
    for element in elements {
        let canon_elem: Option<CanonBlockKind> = match element {
            Element::Heading(heading) =>
                Some(CanonBlockKind::Heading {
                    level: heading.level,
                    text: unpack_content(&heading.content),
                }),
            Element::Paragraph(paragraph) =>
                Some(CanonBlockKind::Paragraph {
                    text: unpack_content(&paragraph.content),
                }),
            Element::List(list) =>
                Some(CanonBlockKind::List {
                    list: convert_list(list),
                }),
            Element::Table(table) =>
                Some(CanonBlockKind::Table {
                    rows: convert_table(table),
                }),
            Element::Image(img) => Some(CanonBlockKind::Image { caption: img.alt_text.clone() }),
            Element::CodeBlock(block) =>
                Some(CanonBlockKind::CodeBlock {
                    text: block.content.to_string(),
                    lang: block.language.clone(),
                }),
            Element::Endnote(note) | Element::Footnote(note) =>
                Some(CanonBlockKind::Note { content: convert_elems_canon(&note.content) }),
            Element::PageBreak => Some(CanonBlockKind::PageBreak),
            Element::ThematicBreak => Some(CanonBlockKind::ThematicBreak),
            Element::TextBox(tb) =>
                Some(CanonBlockKind::TextBox { content: convert_elems_canon(&tb.content) }),
            _ => None,
        };
        if let Some(elem) = canon_elem {
            output.push(elem);
        }
    }

    CanonContent::new(output)
}

fn convert_table(table: &Table) -> Vec<Vec<CanonContent>> {
    let mut canon_table: Vec<Vec<CanonContent>> = Vec::new();
    for row in &table.rows {
        let mut canon_row: Vec<CanonContent> = Vec::new();
        for cell in &row.cells {
            canon_row.push(convert_elems_canon(&cell.content));
        }
        canon_table.push(canon_row);
    }
    canon_table
}

fn convert_list(list: &List) -> CanonList {
    CanonList {
        ordered: list.ordered,
        items: list.items
            .iter()
            .map(|item| CanonBlockKind {
                content: convert_elems_canon(&item.content),
                nested: if item.nested == None {
                    None
                } else {
                    Some(
                        item.nested
                            .iter()
                            .map(|nested| convert_list(&nested))
                            .collect()
                    )
                },
            })
            .collect(),
    }
}

fn unpack_content(inline_content: &[InlineContent]) -> String {
    let mut output = String::new();
    for content in inline_content {
        match content {
            InlineContent::Text(t) => output.push_str(&t.text),
            InlineContent::LineBreak => output.push('\n'),
            _ => (),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use core::panic;

    use super::*;

    #[test]
    fn test_office_extraction() {
        let text = extract_office_file(r"C:\Users\b\Documents\Dean's list essay.docx");
        match text {
            Ok(text) => print!("{}", text),
            Err(e) => print!("{}", e),
        }
    }

    #[test]
    fn test_chunking() {
        let text = extract_office_file(r"C:\Users\b\Documents\Co-captain pres.pptx").unwrap();

        let chunks = chunk_markdown(&text);
        println!("{}", chunks.len());

        for chunk in chunks {
            println!("{}", chunk);
        }
    }

    #[test]
    fn test_conversion_canon() {
        let doc = extract_office_file_ir(r"C:\Users\b\Documents\Co-captain pres.pptx").unwrap();

        let canon_doc = convert_canon(&doc);
    }
}
