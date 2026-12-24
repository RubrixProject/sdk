//! What players do.

use game_interface::{buttons, inbox};
use glam::{Quat, Vec2, Vec3, vec2, vec3};

use crate::direction_at;

/// Something a player can press. Which key that is, the engine decides, and later the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Button(u32);

impl Button {
    /// Usually the space bar.
    pub const JUMP: Button = Button(buttons::JUMP);
    /// Usually Shift.
    pub const RUN: Button = Button(buttons::RUN);
    /// To open, take, or talk. Usually E.
    pub const USE: Button = Button(buttons::USE);
    /// What players do most. The left mouse button.
    pub const FIRST: Button = Button(buttons::FIRST);
    /// The right mouse button.
    pub const SECOND: Button = Button(buttons::SECOND);
    /// This and the next three have no meaning of their own. Usually the keys 1 to 4.
    pub const ONE: Button = Button(buttons::ONE);
    pub const TWO: Button = Button(buttons::TWO);
    pub const THREE: Button = Button(buttons::THREE);
    pub const FOUR: Button = Button(buttons::FOUR);
}

/// One player during this tick. All of them are in [`World::players`](crate::World::players).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// A number made for this game.
    pub player: u32,
    buttons: u32,
    before: u32,
    axes: [f32; 4],
}

impl Input {
    pub(crate) fn new(now: &inbox::Input, before: u32) -> Input {
        Input { player: now.player, buttons: now.buttons, before, axes: now.axes }
    }
    pub(crate) fn buttons(&self) -> u32 {
        self.buttons
    }

    /// Is the button down?
    pub fn holds(&self, button: Button) -> bool {
        self.buttons & button.0 != 0
    }
    /// Did it go down in this tick?
    pub fn presses(&self, button: Button) -> bool {
        self.buttons & !self.before & button.0 != 0
    }
    /// Did it come up in this tick?
    pub fn releases(&self, button: Button) -> bool {
        self.before & !self.buttons & button.0 != 0
    }

    /// Where the player wants to go in the world. Lies flat, and its length is at most 1: multiply it with a speed.
    pub fn walk(&self) -> Vec3 {
        let Vec2 { x: right, y: forward } = self.stick();
        let ahead = direction_at(self.axes[2]);
        ahead * forward + vec3(-ahead.z, 0.0, ahead.x) * right
    }
    /// The same as the player pushes it: to the right and forward.
    pub fn stick(&self) -> Vec2 {
        vec2(self.axes[0], self.axes[1])
    }
    /// The angle around the vertical axis in which the player looks, for a field marked `rotation`.
    pub fn angle(&self) -> f32 {
        self.axes[2]
    }
    /// The direction in which the player looks, also up and down. Its length is 1.
    pub fn look(&self) -> Vec3 {
        Quat::from_rotation_y(self.axes[2]) * Quat::from_rotation_x(self.axes[3]) * Vec3::NEG_Z
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(axes: [f32; 4]) -> Input {
        Input::new(&inbox::Input { player: 1, buttons: 0, axes }, 0)
    }

    #[test]
    fn walking_follows_the_view() {
        let quarter = core::f32::consts::FRAC_PI_2;
        for (axes, way) in [
            ([0.0, 1.0, 0.0, 0.0], Vec3::NEG_Z),
            ([1.0, 0.0, 0.0, 0.0], Vec3::X),
            ([0.0, 1.0, quarter, 0.5], Vec3::NEG_X),
            ([1.0, 0.0, quarter, 0.0], Vec3::NEG_Z),
        ] {
            assert!(input(axes).walk().abs_diff_eq(way, 1e-6), "{axes:?}: {}", input(axes).walk());
        }
        assert!(input([0.0, 0.0, 0.0, quarter]).look().abs_diff_eq(Vec3::Y, 1e-6));
        assert!(input([0.0, 0.0, quarter, 0.0]).look().abs_diff_eq(Vec3::NEG_X, 1e-6));
    }

    #[test]
    fn a_button_goes_down_once() {
        let now = |buttons, before| Input::new(&inbox::Input { buttons, ..Default::default() }, before);
        let first = now(1, 0);
        assert!(first.holds(Button::JUMP) && first.presses(Button::JUMP) && !first.presses(Button::RUN));
        let second = now(1, 1);
        assert!(second.holds(Button::JUMP) && !second.presses(Button::JUMP) && !second.releases(Button::JUMP));
        assert!(now(0, 1).releases(Button::JUMP) && !now(0, 1).holds(Button::JUMP));
    }
}
