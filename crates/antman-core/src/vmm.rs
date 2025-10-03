pub struct MicroVM {
    name: String,
}

impl MicroVM {
    pub fn new(name: String) -> Self {
        Self { name }
    }
    
    pub fn start(&self) -> anyhow::Result<()> {
        Ok(())
    }
}
