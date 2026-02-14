#[derive(Clone,Debug)]
pub struct PhiTrait{
    pub name: String,
}
impl PhiTrait {
    pub fn new(name: String) -> PhiTrait {
        PhiTrait { name }
    }
}