use std::collections::HashMap;
use pdf_oxide::structure::{ StructChild, StructElem, StructTreeRoot, StructType };
use pdf_oxide::{ PdfDocument, StructuredPage, layout };
use crate::tools::document::canon_ir::{
    CanonBlock,
    CanonBlockKind,
    CanonContent,
    CanonDoc,
    Location,
};

struct McidTextMap {
    map: HashMap<(u32, u32), String>,
}

impl McidTextMap {
    pub fn new() -> Self {
        Self { map: HashMap::new() }
    }

    pub fn insert(&mut self, page: u32, mcid: u32, string: &str) {
        let entry = self.map.entry((page, mcid)).or_default();

        if !entry.is_empty() && !entry.starts_with(' ') && !entry.ends_with(' ') {
            entry.push(' ');
        }

        entry.push_str(string);
    }

    pub fn get(&self, page: u32, mcid: u32) -> Option<&str> {
        self.map.get(&(page, mcid)).map(|s| s.as_str())
    }
}

fn extract_pdf_file(file_path: &str) -> Result<PdfDocument, pdf_oxide::error::Error> {
    let doc = PdfDocument::open(file_path)?;
    Ok(doc)
}

fn convert_canon(doc: PdfDocument) -> Result<CanonDoc, pdf_oxide::error::Error> {
    let page_count = doc.page_count()?;
    let hierarch_doc = doc.extract_hierarchical_content(0).unwrap().unwrap();
    
    let canon_doc = match doc.structure_tree()? {
        Some(tree) => {
            let mut mcid_map = McidTextMap::new();
            for i in 0..page_count {
                let page_num = i as u32;
                doc.extract_spans(i)?
                    .iter()
                    .for_each(|s| (
                        if let Some(mcid) = s.mcid {
                            mcid_map.insert(page_num, mcid, &s.text)
                        }
                    ));
            }
            convert_tagged(tree, mcid_map)
        }
        None => {
            let mut blocks = Vec::new();
            for i in 0..page_count {
                blocks.push(convert_untagged_page(doc.extract_structured(i)?, i));
            }
            CanonDoc {
                content: CanonContent::new(blocks),
            }
        }
    };

    Ok(canon_doc)
}

fn convert_tagged(tree: StructTreeRoot, mcid_map: McidTextMap) -> CanonDoc {
    for elem in &tree.root_elements {
        let text = convert_struct_elem(elem, &mcid_map, None);
        convert_struct_type(&elem.struct_type, text);
    }

    CanonDoc {
        content: CanonContent::new(Vec::new()),
    }
}

fn convert_struct_elem(
    elem: &StructElem,
    mcid_map: &McidTextMap,
    current_page: Option<u32>
) -> String {
    let text = if let Some(t) = &elem.actual_text {
        t.to_owned()
    } else {
        elem.children
            .iter()
            .map(|child| convert_struct_child(child, mcid_map, current_page))
            .collect()
    };
    text
}

fn convert_struct_child(
    struct_child: &StructChild,
    mcid_map: &McidTextMap,
    current_page: Option<u32>
) -> String {
    match struct_child {
        StructChild::StructElem(elem) => { convert_struct_elem(&**elem, mcid_map, current_page) }
        StructChild::MarkedContentRef { mcid, page, scope } => {
            mcid_map.get(*page, *mcid).map_or_else(String::new, |t| t.to_owned())
        }
        StructChild::ObjectRef(obj_num, generation) => { todo!() }
    }
}

fn convert_struct_type(struct_type: &StructType, text: String) -> CanonBlockKind {
    match struct_type {
        StructType::P => CanonBlockKind::Paragraph { text },
        StructType::H => CanonBlockKind::Heading { level: 0, text },
        StructType::H1 => CanonBlockKind::Heading { level: 1, text },
        StructType::H2 => CanonBlockKind::Heading { level: 2, text },
        StructType::H3 => CanonBlockKind::Heading { level: 3, text },
        StructType::H4 => CanonBlockKind::Heading { level: 4, text },
        StructType::H5 => CanonBlockKind::Heading { level: 5, text },
        StructType::H6 => CanonBlockKind::Heading { level: 6, text },

        | StructType::Document
        | StructType::Part
        | StructType::Art
        | StructType::Sect
        | StructType::Div =>
            CanonBlockKind::Section {
                title: if text.is_empty() {
                    None
                } else {
                    Some(text)
                },
                content,
            },

        StructType::L | StructType::LI | StructType::Lbl | StructType::LBody =>
            CanonBlockKind::List {
                ordered: false,
                items: vec![content],
            },

        | StructType::Table
        | StructType::TR
        | StructType::TH
        | StructType::TD
        | StructType::THead
        | StructType::TBody
        | StructType::TFoot =>
            CanonBlockKind::Table {
                rows: vec![vec![CanonContent::from_string(text, Location::default())]],
            },

        StructType::Code => CanonBlockKind::CodeBlock { text, lang: None },
        StructType::Formula =>
            CanonBlockKind::CodeBlock {
                text,
                lang: Some("math".to_string()),
            },

        StructType::Note => CanonBlockKind::Note { content },
        StructType::Quote | StructType::Form => CanonBlockKind::TextBox { content },
        StructType::Annot =>
            CanonBlockKind::Comment {
                id: String::new(),
                author: None,
                text,
            },
        StructType::Figure =>
            CanonBlockKind::Image {
                src: None,
                caption: if text.is_empty() {
                    None
                } else {
                    Some(text.clone())
                },
                ocr_text: if text.is_empty() {
                    None
                } else {
                    Some(text)
                },
            },

        | StructType::Span
        | StructType::Reference
        | StructType::BibEntry
        | StructType::Link
        | StructType::WB => CanonBlockKind::Paragraph { text },

        StructType::Custom(src_format) =>
            CanonBlockKind::Raw { src_format: src_format.to_owned(), text },
    }
}

fn convert_untagged_page(page: StructuredPage, page_num: usize) -> CanonBlock {
    let loc = Location::new().with_page(page_num);
    let blocks = page.regions
        .into_iter()
        .map(|region| {
            let text = region.text;

            match region.kind {
                pdf_oxide::RegionRole::BodyBlock => CanonBlock::new_paragraph(text, loc),
                pdf_oxide::RegionRole::StructuralHeading { level } =>
                    CanonBlock::new_heading(level, text, loc),
                pdf_oxide::RegionRole::MarginalLabel => todo!(),
                pdf_oxide::RegionRole::Header => todo!(),
                pdf_oxide::RegionRole::Footer => todo!(),
                pdf_oxide::RegionRole::PageNumber => todo!(),
                pdf_oxide::RegionRole::Artifact => todo!(),
            }
        })
        .collect();

    CanonBlock::new_section(None, CanonContent::new(blocks), loc)
}

#[cfg(test)]
mod tests {
    use core::panic;
    use serde_json::json;
    use std::fs;
    use super::*;

    #[test]
    fn test_pdf_extraction() {
        let text = extract_pdf_file(
            r"C:\Users\b\Documents\2023-2024 FRC Membership Agreement (1).pdf"
        );
    }
}
