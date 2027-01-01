use super::{Shared, Status};
use crate::message::{Kaiju, Message};
use crate::seat::PlayerId;

pub(super) fn kaiju(shared: &mut Shared) -> Status {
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
    let status = Status::Kaiju;
    shared.call_players(&status, messages);
    status
}
