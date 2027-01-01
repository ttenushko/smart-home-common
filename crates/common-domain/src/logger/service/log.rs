use alloc::string::String;
use core::error::Error;

pub trait Log: Send + Sync {
    fn v(&self, lazy_msg: &dyn Fn() -> String);
    fn v_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String);

    fn d(&self, lazy_msg: &dyn Fn() -> String);
    fn d_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String);

    fn i(&self, lazy_msg: &dyn Fn() -> String);
    fn i_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String);

    fn w(&self, lazy_msg: &dyn Fn() -> String);
    fn w_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String);

    fn e(&self, lazy_msg: &dyn Fn() -> String);
    fn e_err(&self, error: &dyn Error, lazy_msg: &dyn Fn() -> String);
}
