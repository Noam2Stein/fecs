use std::fmt::Debug;

use crate::{Commands, Components, Entity};

impl<'a> Commands<'a, Entity> {
    pub fn insert<T: Components>(&mut self, components: T) {
        let _ = components;
        todo!()
    }

    pub fn remove<T: Components>(&mut self) {
        todo!()
    }

    pub fn despawn(self) {
        todo!()
    }
}

impl<'a> Debug for Commands<'a, Entity> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = f;
        todo!()
    }
}
