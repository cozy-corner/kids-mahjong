use super::{Phase, Shared};
use crate::message::{Kaiju, Message};
use crate::seat::PlayerId;

pub(super) fn kaiju(shared: &mut Shared) -> Phase {
    let messages = PlayerId::ALL
        .map(|id| {
            let kaiju = Kaiju {
                id,
                rule: shared.rule.clone(),
                qijia: shared.qijia,
            };
            (id, Message::Kaiju(kaiju))
        })
        .to_vec();
    let phase = Phase::Kaiju;
    shared.call_players(&phase, messages);
    phase
}
