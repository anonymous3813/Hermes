use super::canon_ir::{CanonBlock, CanonDoc};
pub use super::canon_ir::CanonBlockKind;
pub struct Heading {
    level: u8,
    text: String
}
pub struct Chunk {
    headings: Vec<Heading>,
    content: String,
    index: usize,
    
    chunk_id: String,
    next_chunk_id: Option<String>,
    prev_chunk_id: Option<String>,
    src_path: String
}

pub fn chunk_ir(doc: CanonDoc) -> Result<Vec<Chunk>, Box<dyn std::error::Error>> {
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut current_chunk = Chunk {
        headings: Vec::new(),
        content: String::new(),
        index: 0,
        chunk_id: String::new(),
        next_chunk_id: None,
        prev_chunk_id: None,
        src_path: String::new()
    };

    for block in doc.content.blocks {
        match block.kind {
            CanonBlockKind::Heading { level, text } => {
                current_chunk.headings.push(Heading { level, text });
            },
            CanonBlockKind::Paragraph { text } => {
                current_chunk.content.push_str(&text);
                current_chunk.content.push('\n');
            },
            CanonBlockKind::List { ordered, items } => todo!(),
            CanonBlockKind::Table { rows } => todo!(),
            CanonBlockKind::Image { src, caption, ocr_text } => todo!(),
            CanonBlockKind::CodeBlock { text, lang } => todo!(),
            CanonBlockKind::Note { content } => todo!(),
            CanonBlockKind::TextBox { content } => todo!(),
            CanonBlockKind::Section { title, content } => todo!(),
            CanonBlockKind::PageBreak => todo!(),
            CanonBlockKind::ThematicBreak => todo!(),
            CanonBlockKind::Comment { id, author, text } => todo!(),
            CanonBlockKind::Raw { src_format, text } => todo!(),
                    }
    }

    if !current_chunk.content.is_empty() || !current_chunk.headings.is_empty() {
        chunks.push(current_chunk);
    }

    Ok(chunks)

}
