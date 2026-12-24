//! A reusable walk test for authored scenery. The start argument is x,y,z in metres.
//! Use WASD, Shift, Space and 1 to return to the start.
use sdk::prelude::*;

#[table(replicated, important)]
pub struct Visitor {
    #[field(player)]
    pub player: u32,
    #[field(position)]
    pub position: Vec3,
    #[field(rotation)]
    pub yaw: f32,
    #[field(look,default=Asset::FIGURE)]
    pub avatar: Asset,
    #[field(colour)]
    pub coat: Colour,
    #[field(body,default=Body::CHARACTER)]
    pub body: Body,
    #[field(walk)]
    pub walk: Vec3,
    #[field(ground)]
    pub grounded: bool,
    #[field(velocity)]
    pub velocity: Vec3,
    #[field(jump)]
    pub reset: u32,
}
#[table(replicated, owner)]
pub struct Camera {
    #[field(player)]
    pub player: u32,
    #[field(follow)]
    pub target: Id<Visitor>,
    #[field(eye,default=vec3(0.,2.15,0.))]
    pub eye: Vec3,
    #[field(distance, default = 4.5)]
    pub distance: f32,
}
#[game(ticks = 60)]
pub struct Explorer {
    visitors: Table<Visitor>,
    cameras: Table<Camera>,
    #[scratch]
    origin: Vec3,
}
impl Game for Explorer {
    fn start(&mut self, world: &mut World) {
        let mut coords = world.argument().split(',').map(|s| s.parse::<f32>().unwrap_or_default());
        self.origin = Vec3::from_array(std::array::from_fn(|_| coords.next().unwrap_or_default()));
    }
    fn tick(&mut self, world: &mut World) {
        self.visitors.retain(|v| world.player(v.player).is_some());
        self.cameras.retain(|c| world.player(c.player).is_some());
        for input in world.players() {
            let player = input.player;
            if !self.visitors.columns().player.contains(&player) {
                let coat = Colour([0x459bf0, 0xff7848, 0x71d9a6, 0xffbe38][player as usize % 4]);
                let position = self.origin
                    + vec3((player.saturating_sub(1) % 6) as f32, 0., (player.saturating_sub(1) / 6) as f32);
                let target = self.visitors.insert(Visitor { player, position, coat, ..Visitor::default() });
                self.cameras.insert(Camera { player, target, ..Camera::default() });
            }
        }
        self.predict(world);
        if world.tick().is_multiple_of(60)
            && let Some(p) = self.visitors.columns().position.first()
        {
            log!("position {:.3} {:.3} {:.3}, grounded {}", p.x, p.y, p.z, self.visitors.columns().grounded[0]);
        }
    }
    fn predict(&mut self, world: &mut World) {
        let v = self.visitors.columns_mut();
        for i in 0..v.player.len() {
            let Some(input) = world.player(v.player[i]) else { continue };
            v.yaw[i] = input.angle();
            v.walk[i] = input.walk() * if input.holds(Button::RUN) { 7. } else { 4. };
            if input.presses(Button::JUMP) && v.grounded[i] {
                v.velocity[i].y = 5.5;
                world.play_sound(sounds::JUMP, v.position[i], 0.5);
            }
            if input.presses(Button::ONE) || v.position[i].y < self.origin.y - 18. {
                v.position[i] = self.origin;
                v.velocity[i] = Vec3::ZERO;
                v.reset[i] = v.reset[i].wrapping_add(1);
            }
        }
    }
}
