use std::collections::HashMap;

use actix::prelude::*;
use tokio::sync::mpsc;

#[derive(Message)]
#[rtype(result = "usize")]
pub struct Subscribe {
    pub tx: mpsc::UnboundedSender<CounterUpdate>,
}

#[derive(Message)]
#[rtype(result = "()")]
pub struct Unsubscribe {
    pub id: usize,
}

#[derive(Message)]
#[rtype(result = "i64")]
pub struct ApplyDelta {
    pub delta: i64,
}

#[derive(Message)]
#[rtype(result = "i64")]
pub struct GetCount;

#[derive(Message, Clone, Copy)]
#[rtype(result = "()")]
pub struct CounterUpdate {
    pub count: i64,
}

pub struct CounterActor {
    next_id: usize,
    count: i64,
    subscribers: HashMap<usize, mpsc::UnboundedSender<CounterUpdate>>,
}

impl CounterActor {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            count: 0,
            subscribers: HashMap::new(),
        }
    }

    fn broadcast(&mut self) {
        let msg = CounterUpdate { count: self.count };
        self.subscribers.retain(|_, tx| tx.send(msg).is_ok());
    }
}

impl Default for CounterActor {
    fn default() -> Self {
        Self::new()
    }
}

impl Actor for CounterActor {
    type Context = Context<Self>;
}

impl Handler<Subscribe> for CounterActor {
    type Result = usize;

    fn handle(&mut self, msg: Subscribe, _ctx: &mut Self::Context) -> Self::Result {
        let id = self.next_id;
        self.next_id += 1;
        self.subscribers.insert(id, msg.tx);
        id
    }
}

impl Handler<Unsubscribe> for CounterActor {
    type Result = ();

    fn handle(&mut self, msg: Unsubscribe, _ctx: &mut Self::Context) -> Self::Result {
        self.subscribers.remove(&msg.id);
    }
}

impl Handler<ApplyDelta> for CounterActor {
    type Result = i64;

    fn handle(&mut self, msg: ApplyDelta, _ctx: &mut Self::Context) -> Self::Result {
        self.count = self.count.saturating_add(msg.delta);
        self.broadcast();
        self.count
    }
}

impl Handler<GetCount> for CounterActor {
    type Result = i64;

    fn handle(&mut self, _msg: GetCount, _ctx: &mut Self::Context) -> Self::Result {
        self.count
    }
}
