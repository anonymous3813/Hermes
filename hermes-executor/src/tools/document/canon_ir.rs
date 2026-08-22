use std::vec;

use blake3::{ Hash, Hasher, hash };
use serde::{ Serialize, Serializer };

fn hash_with(f: impl FnOnce(&mut Hasher)) -> Hash {
    let mut hasher = Hasher::new();
    f(&mut hasher);
    hasher.finalize()
}

fn serialize_hash<S>(hash: &Hash, serializer: S) -> Result<S::Ok, S::Error> where S: Serializer {
    let hex = hash.to_hex().to_string();
    serializer.serialize_str(&hex[..16])
}

#[derive(Debug, Serialize)]
pub struct CanonDoc {
    pub content: CanonContent,
}

impl CanonDoc {
    pub fn new(content: CanonContent) -> Self {
        Self { content }
    }
}

#[derive(Debug, Serialize)]
pub struct CanonContent {
    #[serde(serialize_with = "serialize_hash")]
    pub hash: Hash,
    pub blocks: Vec<CanonBlock>,
    pub num_bytes: usize,
}

impl CanonContent {
    pub fn new(blocks: Vec<CanonBlock>) -> Self {
        let mut num_bytes = 0;
        let hash = hash_with(|h| {
            for block in &blocks {
                h.update(block.hash.as_bytes());
                num_bytes += block.num_bytes;
            }
        });

        CanonContent { hash, blocks, num_bytes }
    }

    pub fn from_string(value: String, loc: Location) -> Self {
        let hash = hash(value.as_bytes());
        let num_bytes = value.len();
        let blocks = Vec::from([CanonBlock::new_paragraph(value, loc)]);
        Self { hash, blocks, num_bytes }
    }
}

#[derive(Default, Debug, Serialize, Copy, Clone)]
pub struct Location {
    pub page: Option<usize>,
    pub cell: Option<CellLocation>,
}

impl Location {
    pub fn new() -> Self {
        Location::default()
    }
    pub fn with_cell(mut self, row: usize, col: usize) -> Self {
        self.cell = Some(CellLocation { row, col });
        self
    }
    pub fn with_page(mut self, page: usize) -> Self {
        self.page = Some(page);
        self
    }
}

#[derive(Default, Debug, Serialize, Clone, Copy)]
pub struct CellLocation {
    row: usize,
    col: usize,
}

#[derive(Debug, Serialize)]
pub struct CanonBlock {
    #[serde(serialize_with = "serialize_hash")]
    pub hash: Hash,
    pub kind: CanonBlockKind,
    pub loc: Location,
    pub num_bytes: usize,
}

impl CanonBlock {
    pub fn from_block_kind(block_kind: CanonBlockKind, loc: Location) -> Self {
        match block_kind {
            CanonBlockKind::Heading { level, text } => CanonBlock::new_heading(level, text, loc),
            CanonBlockKind::Paragraph { text } => CanonBlock::new_paragraph(text, loc),
            CanonBlockKind::List { ordered, items } => CanonBlock::new_list(ordered, items, loc),
            CanonBlockKind::Table { rows } => CanonBlock::new_table(rows, loc),
            CanonBlockKind::Image { src, caption, ocr_text } =>
                CanonBlock::new_image(src, caption, ocr_text, loc),
            CanonBlockKind::CodeBlock { text, lang } => CanonBlock::new_code_block(text, lang, loc),
            CanonBlockKind::Note { content } => CanonBlock::new_note(content, loc),
            CanonBlockKind::TextBox { content } => CanonBlock::new_text_box(content, loc),
            CanonBlockKind::Section { title, content } =>
                CanonBlock::new_section(title, content, loc),
            CanonBlockKind::PageBreak => CanonBlock::new_page_break(loc),
            CanonBlockKind::ThematicBreak => CanonBlock::new_thematic_break(loc),
            CanonBlockKind::Comment { id, author, text } =>
                CanonBlock::new_comment(id, author, text, loc),
            CanonBlockKind::Raw { src_format, text } => CanonBlock::new_raw(src_format, text, loc),
        }
    }

    pub fn new_heading(level: u8, text: String, loc: Location) -> Self {
        let num_bytes = text.len();
        let hash = hash_with(|h| {
            h.update(b"heading");
            h.update(&[level]);
            h.update(text.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Heading { level, text },
            loc,
            num_bytes,
        }
    }

    pub fn new_paragraph(text: String, loc: Location) -> Self {
        let num_bytes = text.len();
        let hash = hash_with(|h| {
            h.update(b"paragraph");
            h.update(text.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Paragraph { text },
            loc,
            num_bytes,
        }
    }

    pub fn new_list(ordered: bool, items: Vec<CanonContent>, loc: Location) -> Self {
        let mut num_bytes = 0;
        let hash = hash_with(|h| {
            h.update(b"list");
            h.update(&[ordered as u8]);

            for item in &items {
                h.update(item.hash.as_bytes());
                num_bytes += item.num_bytes;
            }
        });

        Self {
            hash,
            kind: CanonBlockKind::List { ordered, items },
            loc,
            num_bytes,
        }
    }

    pub fn new_table(rows: Vec<Vec<CanonContent>>, loc: Location) -> Self {
        let mut num_bytes = 0;
        let hash = hash_with(|h| {
            h.update(b"table");

            for (r_idx, row) in rows.iter().enumerate() {
                h.update(&r_idx.to_le_bytes());
                for (c_idx, cell) in row.iter().enumerate() {
                    h.update(&c_idx.to_le_bytes());
                    h.update(cell.hash.as_bytes());
                    num_bytes += cell.num_bytes;
                }
            }
        });

        Self {
            hash,
            kind: CanonBlockKind::Table { rows },
            loc,
            num_bytes,
        }
    }

    pub fn new_image(
        src: Option<String>,
        caption: Option<String>,
        ocr_text: Option<String>,
        loc: Location
    ) -> Self {
        let mut num_bytes = 0;

        let hash = hash_with(|h| {
            h.update(b"image");

            if let Some(caption) = &caption {
                h.update(caption.as_bytes());
                num_bytes += caption.len();
            }

            if let Some(text) = &ocr_text {
                h.update(text.as_bytes());
                num_bytes += text.len();
            }
        });

        Self {
            hash,
            kind: CanonBlockKind::Image {
                src,
                caption,
                ocr_text,
            },
            loc,
            num_bytes,
        }
    }

    pub fn new_code_block(text: String, lang: Option<String>, loc: Location) -> Self {
        let num_bytes = text.len();
        let hash = hash_with(|h| {
            h.update(b"code_block");
            h.update(text.as_bytes());

            if let Some(lang) = &lang {
                h.update(lang.as_bytes());
            }
        });

        Self {
            hash,
            kind: CanonBlockKind::CodeBlock { text, lang },
            loc,
            num_bytes,
        }
    }

    pub fn new_note(content: CanonContent, loc: Location) -> Self {
        let num_bytes = content.num_bytes;
        let hash = hash_with(|h| {
            h.update(b"note");
            h.update(content.hash.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Note { content },
            loc,
            num_bytes,
        }
    }

    pub fn new_text_box(content: CanonContent, loc: Location) -> Self {
        let num_bytes = content.num_bytes;
        let hash = hash_with(|h| {
            h.update(b"text_box");
            h.update(content.hash.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::TextBox { content },
            loc,
            num_bytes,
        }
    }

    pub fn new_section(title: Option<String>, content: CanonContent, loc: Location) -> Self {
        let mut num_bytes = content.num_bytes;
        let hash = hash_with(|h| {
            h.update(b"section");

            if let Some(title) = &title {
                h.update(title.as_bytes());
                num_bytes += title.len();
            }

            h.update(content.hash.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Section { title, content },
            loc,
            num_bytes,
        }
    }

    pub fn new_page_break(loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"page_break");
        });

        Self {
            hash,
            kind: CanonBlockKind::PageBreak,
            loc,
            num_bytes: 0,
        }
    }

    pub fn new_thematic_break(loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"thematic_break");
        });

        Self {
            hash,
            kind: CanonBlockKind::ThematicBreak,
            loc,
            num_bytes: 0,
        }
    }

    pub fn new_comment(id: String, author: Option<String>, text: String, loc: Location) -> Self {
        let num_bytes = text.len();
        let hash = hash_with(|h| {
            h.update(b"comment");
            h.update(id.as_bytes());
            h.update(text.as_bytes());

            if let Some(author) = &author {
                h.update(author.as_bytes());
            }
        });

        Self {
            hash,
            kind: CanonBlockKind::Comment { id, author, text },
            loc,
            num_bytes,
        }
    }

    pub fn new_raw(src_format: String, text: String, loc: Location) -> Self {
        let num_bytes = text.len();
        let hash = hash_with(|h| {
            h.update(b"raw");
            h.update(src_format.as_bytes());
            h.update(text.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Raw { src_format, text },
            loc,
            num_bytes,
        }
    }
}

#[derive(Debug, Serialize)]
pub enum CanonBlockKind {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        text: String,
    },
    List {
        ordered: bool,
        items: Vec<CanonContent>,
    },
    Table {
        rows: Vec<Vec<CanonContent>>,
    },
    Image {
        src: Option<String>,
        caption: Option<String>,
        ocr_text: Option<String>,
    },
    CodeBlock {
        text: String,
        lang: Option<String>,
    },
    Note {
        content: CanonContent,
    },
    TextBox {
        content: CanonContent,
    },
    Section {
        title: Option<String>,
        content: CanonContent,
    },
    PageBreak,
    ThematicBreak,
    Comment {
        id: String,
        author: Option<String>,
        text: String,
    },
    Raw {
        src_format: String,
        text: String,
    },
}

//Unsed for now
pub enum CanonInline {
    Text(String),
    Code(String),
    CommentId(String),
    Link {
        text: String,
        hyperlink: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash() {
        let hash = hash_with(|h| {
            h.update(b"paragraph");
        });

        println!("{}", hash);
    }
}
