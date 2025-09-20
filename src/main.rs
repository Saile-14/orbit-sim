use ggez::{Context, GameResult};
use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color};
use std::ops::Mul;



#[derive(Clone, Copy, Debug)]
struct Vec2 
{
    x: f32,
    y: f32,
}

impl Mul<f32> for Vec2
{
    type Output = Self;
    fn mul(self, scalar: f32) -> Self
    {
        Vec2 { x: self.x * scalar, y: self.y * scalar}
    }
}

impl Vec2
{
    fn length(&self) -> f32
    {
        (self.x*self.x +self.y*self.y).sqrt()
    }

    fn normalize(&self) -> Self
    {
        let l = self.length();
        if l > 1.0
        {
            Vec2 { x: self.x/l, y: self.y/l }
        } else { *self }
    }
}

#[derive(Clone, Copy, Debug)]
struct Body {
    pos: Vec2,
    vel: Vec2,
    mass: f32,
}

fn update_bodies(bodies: &mut Vec<Body>, dt: f32)
{
    let g = 0.01;

    let mut accs = vec![ Vec2 { x: 0.0, y: 0.0}; bodies.len()];

    for i in 0..bodies.len() 
    {
        for j in 0..bodies.len()
        {
            if i == j { continue };

            let dir = Vec2
            {
                x: bodies[j].pos.x - bodies[i].pos.x,
                y: bodies[j].pos.y - bodies[i].pos.y,
            };

            let dist = dir.length();
            let force = g * bodies[j].mass * bodies[i].mass / (dist*dist + 0.01);
            let accel = dir.normalize() * (force / bodies[i].mass);

            accs[i] = Vec2 { x: accs[i].x + accel.x, y: accs[i].y + accel.y };
        }
    }

    for i in 0..bodies.len()
    {
        bodies[i].vel.x += accs[i].x * dt;
        bodies[i].vel.y += accs[i].y * dt;
        bodies[i].pos.x += bodies[i].vel.x *dt;
        bodies[i].pos.y += bodies[i].vel.y *dt;
    }
}

struct MainState
{
    bodies: Vec<Body>,
}

impl MainState
{
    fn new() -> GameResult<MainState>
    {
        let bodies = vec![
            Body { pos: Vec2{x:600.0, y:400.0}, vel: Vec2{x:0.0,y:0.0}, mass: 30000.0},
            Body { pos: Vec2{x:800.0, y:400.0}, vel: Vec2{x:0.0,y:0.707}, mass: 1.0},
            Body { pos: Vec2{x:850.0, y:400.0}, vel: Vec2{x:0.0,y:0.632}, mass: 0.1},
        ];
        Ok(MainState { bodies })
    }
}

impl EventHandler for MainState
{
    fn update(&mut self, _ctx: &mut Context) -> GameResult
    {
        update_bodies(&mut self.bodies, 1.0);
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult
    {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);
        for body in &self.bodies
        {
            let circle = graphics::Mesh::new_circle(
                ctx,
                graphics::DrawMode::fill(),
                [body.pos.x, body.pos.y],
                if body.mass > 1000.0 { 20.0 } 
                else if body.mass > 10.0 { 6.0 } 
                 else { 3.0 },
                0.1,
                if body.mass > 1000.0 { Color::YELLOW } 
                else if body.mass >= 1.0 { Color::GREEN } 
                 else { Color::BLUE},
            )?;
            canvas.draw(&circle, graphics::DrawParam::default());
        }
        canvas.finish(ctx)?;
        Ok(())
    }
}


fn main() -> GameResult
{
    let (ctx, event_loop) = ggez::ContextBuilder::new("norbits", "yaboi")
        .window_setup(ggez::conf::WindowSetup::default().title("orbits!"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(1200.0, 800.0))
        .build()?;
    let state = MainState::new()?;
    event::run(ctx, event_loop, state)
    
}

