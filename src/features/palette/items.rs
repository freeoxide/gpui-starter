pub trait PaletteEntry {
    fn name(&self) -> &str;

    fn description(&self) -> Option<&str> {
        None
    }
}
