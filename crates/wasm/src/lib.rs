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
use mahjong_core::rule::Rule;
use tsify::{Ts, Tsify};
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

/// JavaScript から進める対局。
#[wasm_bindgen]
pub struct Game(Table);

#[wasm_bindgen]
impl Game {
    /// 対局を作る。起家と山は `seed` で決まる。`rule`・`cpus` を省けば初期値、不正なら例外にする。
    #[wasm_bindgen(constructor)]
    pub fn new(
        seed: u64,
        rule: Option<Ts<notation::Rule>>,
        cpus: Option<Ts<notation::Cpus>>,
    ) -> Result<Game, JsError> {
        let rule = match rule {
            Some(rule) => notation::rule(&rule.to_rust()?)?,
            None => Rule::default(),
        };
        let cpus = match cpus {
            Some(cpus) => cpus.to_rust()?,
            None => notation::Cpus::default(),
        };
        Ok(Game(Table::new(rule, Seed(seed), cpus)))
    }

    /// 次の返答が要るところか、終局まで進める。許されない返答なら例外にし、状態を変えない。
    pub fn step(&mut self, reply: Option<Ts<notation::Reply>>) -> Result<Ts<StepOutput>, JsError> {
        let reply = reply.map(|reply| reply.to_rust()).transpose()?;
        Ok(self.0.step(reply)?.into_ts()?)
    }
}
