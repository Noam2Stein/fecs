use std::{fmt::Debug, marker::PhantomData};

use crate::{Component, Entity, SystemParam, removed::Iter};

pub struct Removed<'a, T> {
    entities: &'a [Entity],
    _marker: PhantomData<T>,
}

impl<'a, T> Removed<'a, T> {
    pub fn iter(&self) -> impl Iterator<Item = Entity> {
        self.entities.iter().copied()
    }
}

impl<'a, T> Debug for Removed<'a, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = f;
        todo!()
    }
}

impl<'a, T> Clone for Removed<'a, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, T> Copy for Removed<'a, T> {}

impl<'a, T> IntoIterator for Removed<'a, T> {
    type IntoIter = Iter<'a>;
    type Item = Entity;

    fn into_iter(self) -> Self::IntoIter {
        Iter {
            entities: self.entities.iter(),
        }
    }
}

impl<T: Component> SystemParam for Removed<'static, T> {
    type WithLifetime<'a> = Removed<'a, T>;
}

impl SystemParam for Removed<'static, Entity> {
    type WithLifetime<'a> = Removed<'a, Entity>;
}
