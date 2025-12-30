use crate::Entity;

pub struct Iter<'a> {
    pub(crate) entities: std::slice::Iter<'a, Entity>,
}

impl<'a> Iterator for Iter<'a> {
    type Item = Entity;

    fn next(&mut self) -> Option<Self::Item> {
        self.entities.next().copied()
    }
}
