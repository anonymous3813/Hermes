use std::collections::HashMap;

pub mod document;
pub mod file_system;
pub trait Tool {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;

}

pub struct ToolRegistry{
    tools: HashMap<String, Box<dyn Tool>>
}