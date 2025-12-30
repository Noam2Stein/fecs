pub use fecs_proc_macros::Resource;

pub trait Resource: Sized + Send + Sync + 'static {}
