use crate::{Ecs, Params, Systems};

#[derive(Debug, Clone, Default)]
pub struct Schedule {
    _data: (),
}

impl Schedule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_systems(&mut self, systems: impl Systems) {
        let _ = systems;
        todo!()
    }

    pub fn run(&self, ecs: &mut Ecs, in_parallel: bool) {
        self.run_with(ecs, in_parallel, ());
    }

    pub fn run_with(&self, ecs: &mut Ecs, in_parallel: bool, params: impl Params) {
        let _ = ecs;
        let _ = in_parallel;
        let _ = params;
        todo!()
    }
}
