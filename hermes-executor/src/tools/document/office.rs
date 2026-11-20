use std::io::{ Error, ErrorKind };
use office_oxide::{ Document, DocumentIR };
use office_oxide::ir::{ Element, InlineContent, List, Table };
use crate::tools::document::RagError;

use super::canon_ir::*;

pub fn extract_canon_doc(file_name: &str) -> Result<CanonDoc, RagError> {
    let doc_ir = extract_office_file_ir(file_name).map_err(|_| RagError::FileNotFound)?;
    let canon_doc = convert_canon(doc_ir);
    Ok(canon_doc)
}

fn extract_office_file(file_name: &str) -> Result<String, Error> {
    let doc = Document::open(file_name).map_err(|_|
        Error::new(ErrorKind::InvalidData, "Could not extract data from file")
    )?;

    Ok(doc.to_markdown())
}

fn extract_office_file_ir(file_name: &str) -> Result<DocumentIR, Error> {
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

fn convert_canon(ir: DocumentIR) -> CanonDoc {
    let mut section_blocks = Vec::new();
    for (i, section) in ir.sections.into_iter().enumerate() {
        section_blocks.push(
            CanonBlock::new_section(
                section.title,
                convert_elems_canon(&section.elements, Location::new().with_page(i)),
                Location::new().with_page(i)
            )
        );
    }

    CanonDoc::new(CanonContent::new(section_blocks))
}

fn convert_elems_canon(elements: &[Element], loc: Location) -> CanonContent {
    let mut output: Vec<CanonBlock> = Vec::new();
    for element in elements {
        let canon_elem: Option<CanonBlock> = match element {
            Element::Heading(heading) =>
                Some(CanonBlock::new_heading(heading.level, unpack_content(&heading.content), loc)),

            Element::Paragraph(paragraph) =>
                Some(CanonBlock::new_paragraph(unpack_content(&paragraph.content), loc)),

            Element::List(list) => Some(convert_list(list, loc)),

            Element::Table(table) => Some(CanonBlock::new_table(convert_table(table, loc), loc)),

            Element::Image(img) =>
                Some(CanonBlock::new_image(None, img.alt_text.clone(), None, loc)),

            Element::CodeBlock(block) =>
                Some(
                    CanonBlock::new_code_block(
                        block.content.to_string(),
                        block.language.clone(),
                        loc
                    )
                ),

            Element::Endnote(note) | Element::Footnote(note) =>
                Some(CanonBlock::new_note(convert_elems_canon(&note.content, loc), loc)),

            Element::PageBreak => Some(CanonBlock::new_page_break(loc)),

            Element::ThematicBreak => Some(CanonBlock::new_thematic_break(loc)),

            Element::TextBox(tb) =>
                Some(CanonBlock::new_text_box(convert_elems_canon(&tb.content, loc), loc)),

            _ => None,
        };
        if let Some(elem) = canon_elem {
            output.push(elem);
        }
    }

    CanonContent::new(output)
}

fn convert_table(table: &Table, loc: Location) -> Vec<Vec<CanonContent>> {
    let mut canon_table: Vec<Vec<CanonContent>> = Vec::new();
    for (r_idx, row) in table.rows.iter().enumerate() {
        let mut canon_row: Vec<CanonContent> = Vec::new();
        for (c_idx, cell) in row.cells.iter().enumerate() {
            canon_row.push(convert_elems_canon(&cell.content, loc.with_cell(r_idx, c_idx)));
        }
        canon_table.push(canon_row);
    }
    canon_table
}

fn convert_list(list: &List, loc: Location) -> CanonBlock {
    let mut new_list: Vec<CanonContent> = Vec::new();
    for item in &list.items {
        let mut blocks = convert_elems_canon(&item.content, loc).blocks;
        if let Some(list) = &item.nested {
            blocks.push(convert_list(list, loc));
        }
        new_list.push(CanonContent::new(blocks));
    }

    CanonBlock::new_list(list.ordered, new_list, Location::default())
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
    use std::fs;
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
    fn test_conversion_canon() -> Result<(), Error> {
        let doc = extract_office_file_ir(
            r"C:\Users\b\OneDrive - Bellevue School District\2025-2026 12th grade\Per 6 Civics\AI ethics report.docx"
        ).unwrap();
        //fs::write("office_ir.json", serde_json::to_string_pretty(&doc)?)?;
        let canon_doc = convert_canon(doc);
        fs::write("canon_ir.json", serde_json::to_string_pretty(&canon_doc)?)?;

        Ok(())
    }
}
