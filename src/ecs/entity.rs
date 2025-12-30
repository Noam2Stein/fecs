use std::{any::type_name, fmt::Debug, marker::PhantomData};

use crate::{Component, Components, Ecs};

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity(u64);

#[derive(Clone, Copy)]
pub struct EntityRef<'a> {
    _ecs: &'a Ecs,
}

pub struct EntityMut<'a, Context = Ecs> {
    _ecs: &'a mut Ecs,
    marker: PhantomData<Context>,
}

impl<'a> EntityRef<'a> {
    pub fn id(&self) -> Entity {
        todo!()
    }

    pub fn get<T: Component>(&self) -> Option<&T> {
        todo!()
    }

    pub fn component<T: Component>(&self) -> &T {
        self.get()
            .unwrap_or_else(|| panic!("component `{}` not found", type_name::<T>()))
    }
}

impl<'a, Context> EntityMut<'a, Context> {
    pub fn id(&self) -> Entity {
        todo!()
    }

    pub fn as_ref(&self) -> EntityRef<'_> {
        todo!()
    }

    pub fn get<T: Component>(&self) -> Option<&T> {
        todo!()
    }

    pub fn get_mut<T: Component>(&mut self) -> Option<&mut T> {
        todo!()
    }

    pub fn component<T: Component>(&self) -> &T {
        self.get()
            .unwrap_or_else(|| panic!("component `{}` not found", type_name::<T>()))
    }

    pub fn component_mut<T: Component>(&mut self) -> &mut T {
        self.get_mut()
            .unwrap_or_else(|| panic!("component `{}` not found", type_name::<T>()))
    }
}

impl<'a> EntityMut<'a, Ecs> {
    pub fn insert<T: Components>(&mut self, components: T) {
        let _ = components;
        todo!()
    }

    pub fn remove<T: Components>(&mut self) -> Option<T> {
        todo!()
    }
}

impl<'a> Debug for EntityRef<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = f;
        todo!()
    }
}

impl<'a, Context> Debug for EntityMut<'a, Context> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = f;
        todo!()
    }
}
