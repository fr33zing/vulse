use std::mem;

use bevy::{ecs::system::Commands, platform::collections::HashMap};

mod registry;
pub use registry::*;

const END_ENTITY: u8 = '}' as u8;
const QUOTE: u8 = '"' as u8;

const STATE_READING_KEY: u8 = 0;
const STATE_WAITING_FOR_VALUE: u8 = 1;
const STATE_READING_VALUE: u8 = 2;
const STATE_WAITING_FOR_KEY: u8 = 3;

pub fn parse_entities(data: &[u8]) -> Vec<HashMap<String, String>> {
    let mut entities = Vec::new();
    let mut curr_entity = HashMap::<String, String>::new();
    let mut state = STATE_WAITING_FOR_KEY;
    let mut key_range = 0..0usize;
    let mut start = 0;

    for (i, c) in data.iter().enumerate() {
        match *c {
            END_ENTITY => {
                let entity = mem::take(&mut curr_entity);
                entities.push(entity);
            }
            QUOTE => {
                state += 1;
                state %= STATE_WAITING_FOR_KEY + 1;

                match state {
                    STATE_READING_KEY | STATE_READING_VALUE => start = i + 1,
                    STATE_WAITING_FOR_VALUE => key_range = start..i,
                    STATE_WAITING_FOR_KEY => {
                        let key = data[key_range.clone()].iter().map(|c| *c as char).collect();
                        let value = data[start..i].iter().map(|c| *c as char).collect();
                        curr_entity.insert(key, value);
                    }
                    _ => unreachable!(),
                }
            }
            _ => {}
        }
    }

    entities
}
