use crate::Ecs;

#[derive(Clone)]
pub struct EcsView<'a> {
    _ecs: &'a Ecs,
}
