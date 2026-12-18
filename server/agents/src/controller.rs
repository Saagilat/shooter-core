//! Thin conversion from mechanical intent to the core action contract.
use sim_contract::{ActionPacket, MoveInput};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MotorCommand {
    pub input: MoveInput,
    pub aim_yaw: f64,
    pub aim_pitch: f64,
    pub fire: bool,
    pub ads: bool,
    pub crouch: bool,
    pub reload: bool,
    pub lean: i8,
    pub heal: u8,
    pub drone: bool,
}

#[derive(Debug, Default)]
pub struct Controller;

impl Controller {
    pub fn packet(&self, tick: u64, command: MotorCommand) -> ActionPacket {
        ActionPacket {
            seq: tick,
            tick,
            input: command.input,
            aim_yaw: command.aim_yaw,
            aim_pitch: command.aim_pitch,
            fire: command.fire,
            ads: command.ads,
            crouch: command.crouch,
            reload: command.reload,
            lean: command.lean,
            heal: command.heal,
            drone: command.drone,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_only_adds_packet_identity() {
        let command = MotorCommand {
            input: MoveInput {
                forward: 1.0,
                right: -0.5,
                sprint: true,
                sneak: false,
            },
            aim_yaw: 42.0,
            aim_pitch: -3.0,
            fire: true,
            ..MotorCommand::default()
        };
        let packet = Controller.packet(7, command);
        assert_eq!(packet.seq, 7);
        assert_eq!(packet.tick, 7);
        assert_eq!(packet.input, command.input);
        assert_eq!(packet.aim_yaw, 42.0);
        assert_eq!(packet.aim_pitch, -3.0);
        assert!(packet.fire);
    }
}
