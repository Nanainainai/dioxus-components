use dioxus_core::prelude::Callback;
use std::future::Future;
use std::pin::Pin;

pub type AsyncAction = Callback<(), Pin<Box<dyn Future<Output = Result<(), String>>>>>;
pub type AsyncToggleAction = Callback<bool, Pin<Box<dyn Future<Output = Result<(), String>>>>>;
pub type AsyncStringAction = Callback<String, Pin<Box<dyn Future<Output = Result<(), String>>>>>;
pub type AsyncOptionStringAction = Callback<Option<String>, Pin<Box<dyn Future<Output = Result<(), String>>>>>;
