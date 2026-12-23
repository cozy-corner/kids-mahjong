//! 画面に渡す値と、画面から受ける値。形は電脳麻将に倣う。

#![warn(missing_docs)]

pub mod board;
pub mod game;
pub mod notation;
pub mod player;
#[cfg(test)]
mod testing;

use crate::game::{StepOutput, Table};
use mahjong_core::Seed;
use tsify::{Ts, Tsify};
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

/// JavaScript から進める対局。
#[wasm_bindgen]
pub struct Game(Table);

#[wasm_bindgen]
impl Game {
    /// 対局を作る。起家と山は `seed` で決まる。
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u64) -> Game {
        Game(Table::new(Seed(seed)))
    }

    /// 次の返答が要るところか、終局まで進める。許されない返答なら例外にし、状態を変えない。
    pub fn step(&mut self, reply: Option<Ts<notation::Reply>>) -> Result<Ts<StepOutput>, JsError> {
        let reply = reply.map(|reply| reply.to_rust()).transpose()?;
        Ok(self.0.step(reply)?.into_ts()?)
    }
}
