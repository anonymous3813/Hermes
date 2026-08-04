use std::fs::File;
use std::io::{ self, BufRead, BufReader };
use std::path::Path;
use std::io::{ Error, ErrorKind };
use office_oxide::{ Document, DocumentIR, OfficeError };
use office_oxide::ir::{ Element, InlineContent, Section };

pub fn extract_text_file(file_name: &str) -> io::Result<String> {
    let file = File::open(file_name)?;
    let reader = BufReader::new(file);
    let mut output = String::new();

    for line in reader.lines() {
        let line = line?;
        output.push_str(&line);
        output.push('\n');
    }

    Ok(output)
}
