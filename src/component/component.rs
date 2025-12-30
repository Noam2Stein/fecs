pub use fecs_proc_macros::Component;

pub trait Component: Sized + Send + Sync + 'static {}
