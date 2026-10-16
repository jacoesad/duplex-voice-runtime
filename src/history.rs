use std::collections::HashSet;
use std::sync::Arc;

use crate::domain::{DeliveryIdentity, MainRound};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveredExchange {
    delivery_identity: DeliveryIdentity,
    user_text: Arc<str>,
    assistant_text: Arc<str>,
}

impl DeliveredExchange {
    pub(crate) fn new(
        delivery_identity: DeliveryIdentity,
        user_text: Arc<str>,
        assistant_text: Arc<str>,
    ) -> Self {
        Self {
            delivery_identity,
            user_text,
            assistant_text,
        }
    }

    pub const fn delivery_identity(&self) -> DeliveryIdentity {
        self.delivery_identity
    }

    pub fn user_text(&self) -> &str {
        &self.user_text
    }

    pub fn assistant_text(&self) -> &str {
        &self.assistant_text
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HistorySnapshot {
    exchanges: Arc<[DeliveredExchange]>,
}

impl HistorySnapshot {
    pub fn exchanges(&self) -> &[DeliveredExchange] {
        &self.exchanges
    }

    pub fn len(&self) -> usize {
        self.exchanges.len()
    }

    pub fn is_empty(&self) -> bool {
        self.exchanges.is_empty()
    }
}

#[derive(Debug, Default)]
pub(crate) struct DeliveredHistory {
    exchanges: Vec<DeliveredExchange>,
    identities: HashSet<DeliveryIdentity>,
    rounds: HashSet<MainRound>,
}

impl DeliveredHistory {
    pub(crate) fn snapshot(&self) -> HistorySnapshot {
        HistorySnapshot {
            exchanges: self.exchanges.clone().into(),
        }
    }

    pub(crate) fn contains(&self, identity: DeliveryIdentity) -> bool {
        self.identities.contains(&identity)
    }

    pub(crate) fn has_round(&self, round: MainRound) -> bool {
        self.rounds.contains(&round)
    }

    pub(crate) fn commit(&mut self, exchange: DeliveredExchange) {
        let identity = exchange.delivery_identity();
        let round = identity.main_round();
        if self.identities.contains(&identity) || self.rounds.contains(&round) {
            return;
        }

        self.identities.insert(identity);
        self.rounds.insert(round);
        let index = self
            .exchanges
            .partition_point(|committed| committed.delivery_identity().main_round() <= round);
        self.exchanges.insert(index, exchange);
    }
}
