mod canon_ir;
mod chunk;
mod office;
mod pdf;
mod text;
mod md;

use std::path::Path;
use std::io::{ Error, ErrorKind };
use office::extract_office_file;
use text::extract_text_file;

pub fn extract_text(file_name: &str) -> Result<String, Error> {
    let path = Path::new(file_name);
    let extension = path.extension().and_then(|os_str| os_str.to_str());

    match extension {
        Some("txt") => extract_text_file(file_name),
        Some("docx" | "xlsx" | "pptx" | "doc" | "xls" | "ppt") => extract_office_file(file_name),
        _ => {
            return Err(Error::new(ErrorKind::InvalidInput, "Unsupported file extension"));
        }
    }
}
