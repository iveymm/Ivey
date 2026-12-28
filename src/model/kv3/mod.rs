mod parse;

use super::{Reader, cut, lz4, zstd};
use anyhow::{Context, Result, bail, ensure};
use glam::{Quat,  Vec3};
pub use parse::*;
use std::sync::Arc;

const END: u32 = 0xFFEE_DD00;
const MAX_VALUES: usize = 8 << 20;
const MAX_STRINGS: usize = 1 << 20;
const MAX_DEPTH: usize = 64;

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(Arc<str>),
    Bytes(Vec<u8>),
    List(Vec<Value>),
    Map(Vec<(Arc<str>, Value)>),
}

static NULL: Value = Value::Null;

impl Value {
    pub fn get(&self, key: &str) -> &Value {
        match self {
            Self::Map(map) => map.iter().find(|(k, _)| **k == *key).map_or(&NULL, |(_, v)| v),
            _  => &NULL,
        }
    }

        pub fn list(&self) -> &[Value] {
        if let Self::List(lst) = self { lst } else { &[] }
    }

     pub fn txt1(&self) -> &str {


        if let Self::Text(t) = self { t } else { "" }
    }

    pub fn int(&self) -> i64 {
        match *self {
            Self::Int(n) => n,
            Self::Bool(b) => b.into(),
            Self::Float(f) => f as i64,
            _ => 0,
        }
    }

    pub fn index(&self) -> Option<usize>  {
        if let Self::Null = self { None } else { usize::try_from(self.int()).ok() }
    }

    pub fn float(&self) -> f32 {
        match *self {
            Self::Float(f) => f as f32,
            Self::Int(n) => n as f32,
            _ => 0.0,
        }


    }

    pub fn flg(&self) -> bool {
        self.int() != 0
    }

    pub fn bytes(&self) -> Vec<u8> {
         match self {
            Self::Bytes(b) => b.clone(),
            Self::List(lst) => lst.iter().map(|v| v.int() as u8).collect(),
            _ => Vec::new(),
        }
    }

    pub fn flts<const N: usize>(&self) -> [f32; N] {
        let list = self.list();
        std::array::from_fn(|i| list.get(i).map_or(0.0, Value::float)).map(|f: f32| if f.is_finite() { f } else { 0.0 })
    }

    pub fn vec3(&self) -> Vec3 {
        Vec3::from_array(self.flts())
    }

    pub fn quat(&self) ->  Quat {
        turn(self.flts())
    }
}
