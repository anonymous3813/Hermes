use std::fmt::Error;
use tantivy::{
    DocAddress, Index, IndexReader, IndexWriter, Score, TantivyError, collector::TopDocs, doc, query::{self, QueryParser}, schema::*
};

struct FileSystem {
    index: Index,
    reader: IndexReader,
    writer: IndexWriter,
    file_fields: FileFields,
}

struct FileFields {
    title: Field,
    body: Field,
    id: Field,
}

impl FileFields {
    pub fn new(builder: &mut SchemaBuilder) -> Self {
        let title = builder.add_text_field("title", TEXT | STORED);
        let body = builder.add_text_field("body", TEXT | STORED);
        let id = builder.add_text_field("id", TEXT | STORED);
        Self { title, body, id }
    }

    pub fn from(index: &Index) -> Self {
        let schema = index.schema();
        let title = schema.get_field("title").unwrap();
        let body = schema.get_field("body").unwrap();
        let id = schema.get_field("id").unwrap();

        Self { title, body, id }
    }
}

impl FileSystem {
    fn new() -> Self {
        let index_dir = "./tantivy";
        if let Ok(index) = Index::open_in_dir(index_dir) {
            let file_fields = FileFields::from(&index);
            let reader = index.reader_builder().reload_policy(tantivy::ReloadPolicy::OnCommitWithDelay).try_into().unwrap();
            let writer = index.writer(50_000_000).unwrap();
            return Self { index, reader, writer, file_fields };
        }

        let mut builder = Schema::builder();
        let file_fields = FileFields::new(&mut builder);

        let schema = builder.build();

        let index = Index::create_in_dir(index_dir, schema).unwrap_or_else(|e| match e {
            _ => panic!("Failed to create or open index: {:?}", e),
        });

        let reader = index.reader_builder().reload_policy(tantivy::ReloadPolicy::OnCommitWithDelay).try_into().unwrap();
        let writer = index.writer(50_000_000).unwrap();
        Self { index, reader, writer, file_fields }
    }

    fn search(&self, query_str: &str) {
        let query_parser = QueryParser::for_index(
            &self.index,
            vec![self.file_fields.title, self.file_fields.body],
        );

        let query = query_parser.parse_query(query_str).unwrap();
        let top_docs: Vec<(Score, DocAddress)> = self.reader.searcher()
            .search(&query, &TopDocs::with_limit(10).order_by_score())
            .unwrap();

        for (_score, doc_address) in top_docs {
            let retrieved_doc = self.reader.searcher().doc::<TantivyDocument>(doc_address).unwrap();
            println!("{}", retrieved_doc.to_json(&self.index.schema()));
        }
    }

    fn insert(&mut self) -> Result<(), TantivyError> {
        self.writer.add_document(doc!(
            self.file_fields.title => "The Old Man and the Sea",
            self.file_fields.body => "He was an old man who fished alone in a skiff in \
                    the Gulf Stream and he had gone eighty-four days \
                    now without taking a fish.",
            self.file_fields.id => "1"
        ))?;
        self.writer.commit()?;
        
        Ok(())
    }

    fn delete(&mut self, id: &str) -> Result<(), TantivyError> {
        let term = Term::from_field_text(self.file_fields.id, id);
        self.writer.delete_term(term);
        self.writer.commit()?;
        Ok(())
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_tantivy_creation() -> Result<(), Error> {
        let fs = FileSystem::new();
        print!("Created index at {:?}", fs.index.directory());
        Ok(())
    }

    #[test]
    fn test_tantivy_insert_and_search() -> Result<(), Error> {
        let mut fs = FileSystem::new();
        fs.insert().unwrap();
        fs.search("old man");
        Ok(())
    }
}
