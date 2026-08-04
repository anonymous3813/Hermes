use std::ops::Range;
use blake3::{ Hash, Hasher, hash };

pub struct CanonDoc {
    pub content: CanonContent,
}

pub struct CanonContent {
    pub hash: Hash,
    pub blocks: Vec<CanonBlock>,
}

fn hash_with(f: impl FnOnce(&mut Hasher)) -> Hash {
    let mut hasher = Hasher::new();
    f(&mut hasher);
    hasher.finalize()
}

impl CanonContent {
    pub fn new(blocks: Vec<CanonBlock>) -> Self {
        let hash = hash_with(|h| {
            for block in &blocks {
                h.update(block.hash.as_bytes());
            }
        });

        CanonContent { hash, blocks }
    }
}

impl Default for CanonContent {
    fn default() -> Self {
        Self {
            hash: hash(b"default"),
            blocks: Vec::new()
        }
    }
}

#[derive(Default)]
pub struct Location {
    pub page: Option<u32>,
    pub cell_ref: Option<String>,
}

pub struct CanonBlock {
    pub hash: Hash,
    pub kind: CanonBlockKind,
    pub loc: Location,
}

impl CanonBlock {
    pub fn new_heading(level: u8, text: String, loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"heading");
            h.update(&[level]);
            h.update(text.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Heading { level, text },
            loc,
        }
    }

    pub fn new_paragraph(text: String, loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"paragraph");
            h.update(text.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Paragraph { text },
            loc,
        }
    }

    pub fn new_list(ordered: bool, items: Vec<CanonContent>, loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"list");
            h.update(&[ordered as u8]);

            for item in &items {
                h.update(item.hash.as_bytes());
            }
        });

        Self {
            hash,
            kind: CanonBlockKind::List { ordered, items },
            loc,
        }
    }

    pub fn new_table(rows: Vec<Vec<CanonContent>>, loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"table");

            for cell in rows.iter().flatten() {
                h.update(cell.hash.as_bytes());
            }
        });

        Self {
            hash,
            kind: CanonBlockKind::Table { rows },
            loc,
        }
    }

    pub fn new_image(
        src: Option<String>,
        caption: Option<String>,
        ocr_text: Option<String>,
        loc: Location
    ) -> Self {
        let hash = hash_with(|h| {
            h.update(b"image");

            if let Some(caption) = &caption {
                h.update(caption.as_bytes());
            }

            if let Some(text) = &ocr_text {
                h.update(text.as_bytes());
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
        }
    }

    pub fn new_code_block(text: String, lang: Option<String>, loc: Location) -> Self {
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
        }
    }

    pub fn new_note(content: CanonContent, loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"note");
            h.update(content.hash.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Note { content },
            loc,
        }
    }

    pub fn new_text_box(content: CanonContent, loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"text_box");
            h.update(content.hash.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::TextBox { content },
            loc,
        }
    }

    pub fn new_section(title: Option<String>, content: CanonContent, loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"section");

            if let Some(title) = &title {
                h.update(title.as_bytes());
            }

            h.update(content.hash.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Section { title, content },
            loc,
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
        }
    }

    pub fn new_comment(id: String, author: Option<String>, text: String, loc: Location) -> Self {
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
        }
    }

    pub fn new_raw(src_format: String, text: String, loc: Location) -> Self {
        let hash = hash_with(|h| {
            h.update(b"raw");
            h.update(src_format.as_bytes());
            h.update(text.as_bytes());
        });

        Self {
            hash,
            kind: CanonBlockKind::Raw { src_format, text },
            loc,
        }
    }
}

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
    use core::panic;

    use blake3::hash;

    use super::*;

    #[test]
    fn test_hash() {
        let hash = hash_with(|h| {
            h.update(b"paragraph");
        });

        println!("{}", hash);
    }
}
