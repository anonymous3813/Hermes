mod canon_ir;
mod chunk;
mod md;
mod office;
mod pdf;
mod text;

use canon_ir::CanonDoc;
use std::io::{Error, ErrorKind};
use std::path::Path;
use text::extract_text_file;

pub enum RagError {
    FileNotFound,
    UnsupportedFileExtension,
    ConversionFailure,
}

pub fn extract_canon_doc(file_name: &str) -> Result<CanonDoc, RagError> {
    let path = Path::new(file_name);
    let extension = path.extension().and_then(|os_str| os_str.to_str());

    let doc = match extension {
        Some("md") => md::extract_canon_doc(file_name)?,
        Some("docx" | "xlsx" | "pptx" | "doc" | "xls" | "ppt") => {
            office::extract_canon_doc(file_name)?
        }
        Some("pdf") => pdf::extract_canon_doc(file_name)?,
        _ => {
            return Err(RagError::UnsupportedFileExtension);
        }
    };

    Ok(doc)
}
