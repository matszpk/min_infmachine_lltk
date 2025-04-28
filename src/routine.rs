use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct RoutineHandler {
    name: String,
    label_map: HashMap<String, usize>,
    labels: Vec<usize>,
    // temp_buffer - if true then temp_buffer else mem_address.
    temp_buffer: bool,
    // forward - if true then forward moving else backward moving.
    forward: bool,
}
