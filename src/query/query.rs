use std::marker::PhantomData;

use crate::{
    EcsView, SystemParam,
    query::{Iter, IterMut, QueryData, QueryFilter},
};

pub struct Query<'a, Data, Filter = ()> {
    ecs: EcsView<'a>,
    marker: PhantomData<&'a (Data, Filter)>,
}

pub struct With<T>(T);
pub struct Without<T>(T);
pub struct Added<T>(T);

impl<'a, Data, Filter> Query<'a, Data, Filter>
where
    Data: QueryData,
    Filter: QueryFilter,
{
    pub fn iter(&self) -> impl Iterator<Item = Data::Ref<'_>> {
        Iter {
            ecs: self.ecs.clone(),
            marker: self.marker,
        }
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = Data::Mut<'_>> {
        IterMut {
            ecs: self.ecs.clone(),
            marker: self.marker,
        }
    }
}

impl<'a, Data, Filter> IntoIterator for &'a Query<'a, Data, Filter>
where
    Data: QueryData,
    Filter: QueryFilter,
{
    type IntoIter = Iter<'a, Data, Filter>;
    type Item = Data::Ref<'a>;

    fn into_iter(self) -> Self::IntoIter {
        Iter {
            ecs: self.ecs.clone(),
            marker: self.marker,
        }
    }
}

impl<'a, 'b, Data, Filter> IntoIterator for &'a mut Query<'b, Data, Filter>
where
    Data: QueryData,
    Filter: QueryFilter,
{
    type IntoIter = IterMut<'a, Data, Filter>;
    type Item = Data::Mut<'a>;

    fn into_iter(self) -> Self::IntoIter {
        IterMut {
            ecs: self.ecs.clone(),
            marker: self.marker,
        }
    }
}

impl<Data, Filter> SystemParam for Query<'static, Data, Filter>
where
    Data: QueryData,
    Filter: QueryFilter,
{
    type WithLifetime<'a> = Query<'a, Data, Filter>;
}
