//! Action sanitizing for the creature's body capabilities.
use crate::config::BodyCapabilities;
use crate::protocol::ActionPacket;

/// Drop actions that the creature cannot perform. The controller still sends
/// the same packet shape for every creature; the core masks unsupported input.
pub fn sanitize(mut action: ActionPacket, capabilities: BodyCapabilities) -> ActionPacket {
    if !capabilities.sprint {
        action.input.sprint = false;
    }
    if !capabilities.crouch {
        action.crouch = false;
    }
    if !capabilities.ads {
        action.ads = false;
    }
    if !capabilities.lean {
        action.lean = 0;
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Locomotion;

    fn caps() -> BodyCapabilities {
        BodyCapabilities {
            locomotion: Locomotion::Ground,
            crouch: false,
            lean: false,
            ads: false,
            sprint: false,
        }
    }

    #[test]
    fn unsupported_actions_are_cleared() {
        let action = ActionPacket {
            input: crate::protocol::MoveInput {
                sprint: true,
                ..Default::default()
            },
            crouch: true,
            ads: true,
            lean: -1,
            ..Default::default()
        };
        let action = sanitize(action, caps());
        assert!(!action.input.sprint);
        assert!(!action.crouch);
        assert!(!action.ads);
        assert_eq!(action.lean, 0);
    }

    #[test]
    fn supported_actions_survive() {
        let capabilities = BodyCapabilities {
            crouch: true,
            lean: true,
            ads: true,
            sprint: true,
            ..caps()
        };
        let action = ActionPacket {
            input: crate::protocol::MoveInput {
                sprint: true,
                ..Default::default()
            },
            crouch: true,
            ads: true,
            lean: 1,
            ..Default::default()
        };
        assert_eq!(sanitize(action, capabilities), action);
    }
}
