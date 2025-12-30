use std::marker::PhantomData;

use crate::{
    EcsView,
    query::{QueryData, QueryFilter},
};

pub struct Iter<'a, Data, Filter> {
    pub ecs: EcsView<'a>,
    pub marker: PhantomData<&'a (Data, Filter)>,
}

pub struct IterMut<'a, Data, Filter> {
    pub ecs: EcsView<'a>,
    pub marker: PhantomData<&'a (Data, Filter)>,
}

impl<'a, Data, Filter> Iterator for Iter<'a, Data, Filter>
where
    Data: QueryData,
    Filter: QueryFilter,
{
    type Item = Data::Ref<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

impl<'a, Data, Filter> Iterator for IterMut<'a, Data, Filter>
where
    Data: QueryData,
    Filter: QueryFilter,
{
    type Item = Data::Mut<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
