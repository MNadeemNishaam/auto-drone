use shared::MissionState;

#[derive(Debug, Clone)]
pub struct StateMachine {
    current: MissionState,
}

impl StateMachine {
    pub fn new() -> Self {
        Self {
            current: MissionState::BootCheck,
        }
    }

    pub fn current(&self) -> MissionState {
        self.current
    }

    pub fn transition(&mut self, next: MissionState) {
        self.current = next;
    }
}
