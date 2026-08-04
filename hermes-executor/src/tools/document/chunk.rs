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