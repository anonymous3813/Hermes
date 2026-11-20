use pdf_oxide::elements::StructureElement;
use pdf_oxide::{ PdfDocument, StructuredPage };
use crate::tools::document::RagError;
use crate::tools::document::canon_ir::{ CanonBlock, CanonContent, CanonDoc, Location };

pub fn extract_canon_doc(file_path: &str) -> Result<CanonDoc, RagError> {
    let doc = extract_pdf_file(file_path).map_err(|_| RagError::FileNotFound)?;
    let canon_doc = convert_canon(doc).map_err(|_| RagError::ConversionFailure)?;
    Ok(canon_doc)
}

fn extract_pdf_file(file_path: &str) -> Result<PdfDocument, pdf_oxide::error::Error> {
    let doc = PdfDocument::open(file_path)?;
    Ok(doc)
}

fn convert_canon(doc: PdfDocument) -> Result<CanonDoc, pdf_oxide::error::Error> {
    let page_count = doc.page_count()?;
    let mut blocks = Vec::new();
    for i in 0..page_count {
        blocks.push(convert_untagged_page(doc.extract_structured(i)?, i));
    }

    Ok(CanonDoc::new(CanonContent::new(blocks)))
}

fn convert_untagged_page(page: StructuredPage, page_num: usize) -> CanonBlock {
    let loc = Location::new().with_page(page_num);
    let blocks = page.regions
        .into_iter()
        .filter_map(|region| {
            let text = region.text;

            match region.kind {
                pdf_oxide::RegionRole::BodyBlock => Some(CanonBlock::new_paragraph(text, loc)),
                pdf_oxide::RegionRole::StructuralHeading { level } =>
                    Some(CanonBlock::new_heading(level, text, loc)),
                _ => None,
            }
        })
        .collect();

    CanonBlock::new_section(None, CanonContent::new(blocks), loc)
}

#[cfg(test)]
mod tests {
    use pdf_oxide::converters::ConversionOptions;
    use serde_json::json;
    use std::fs;
    use std::error::Error;
    use super::*;

    #[test]
    fn test_pdf_extraction() {
        let doc = extract_pdf_file(
            r"C:\Users\b\Documents\2023-2024 FRC Membership Agreement (1).pdf"
        ).unwrap();
        let conversion_options = ConversionOptions::default();
        let md = doc.to_markdown_all(&conversion_options).unwrap();
        let _ = fs::write("output.md", md);
    }

    #[test]
    fn test_conversion_canon() -> Result<(), Box<dyn Error>> {
        let doc = extract_pdf_file(
            r"C:\Users\b\Documents\2023-2024 FRC Membership Agreement (1).pdf"
        ).unwrap();
        let canon_doc = convert_canon(doc).unwrap();
        fs::write("canon_ir.json", serde_json::to_string_pretty(&canon_doc)?)?;

        Ok(())
    }
}
