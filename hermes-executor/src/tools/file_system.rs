use tantivy::{ Index, schema::* };
use std::fmt::Error;

struct file_system;

impl file_system {
    fn init_tantivy() -> Result<(), Error> {
        let mut builder = Schema::builder();

        let title = builder.add_text_field("title", TEXT | STORED);
        let body = builder.add_text_field("body", TEXT | STORED);
        let id = builder.add_text_field("id", TEXT | STORED);

        let schema = builder.build();

        match Index::create_in_dir("./tantivy", schema) {
            Ok(_) => println!("Created index!"),
            Err(e) => println!("Error: {e}"),
        }
        Ok(())
    }
}
