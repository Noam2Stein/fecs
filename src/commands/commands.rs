use std::fmt::Debug;

use crate::{Components, Entity, Resource, SystemParam};

pub struct Commands<'a, Target = ()> {
    _marker: std::marker::PhantomData<&'a Target>,
}

impl<'a> Commands<'a> {
    pub fn spawn_empty(&mut self) -> Commands<'_, Entity> {
        todo!()
    }

    pub fn spawn(&mut self, components: impl Components) -> Commands<'_, Entity> {
        let _ = components;
        todo!()
    }

    pub fn entity(&mut self, entity: Entity) -> Commands<'_, Entity> {
        let _ = entity;
        todo!()
    }

    pub fn insert_resource<T: Resource>(&mut self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn remove_resource<T: Resource>(&mut self) {
        todo!()
    }
}

impl<'a> Debug for Commands<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = f;
        todo!()
    }
}

impl SystemParam for Commands<'static> {
    type WithLifetime<'a> = Commands<'a>;
}
