use rand::random_bool;
use raylib::prelude::*;

trait GenImageColor {
    fn gen_image_color(width: i32, height: i32, color: Color) -> Image;
}

impl GenImageColor for Image {
    #[inline]
    fn gen_image_color(width: i32, height: i32, color: Color) -> Image {
        unsafe { Image::from_raw(ffi::GenImageColor(width, height, color)) }
    }
}

#[derive(Eq, PartialEq, Clone)]
enum State {
    Solid,
    Liquid,
}

#[derive(Eq, PartialEq, Clone)]
enum Space {
    Elem {
        name: String,
        color: Color,
        state: State,
        density: u32
    },
    Empty,
}

#[derive(Clone)]
struct World {
    spaces: Vec<Space>,
    width: i32,
    height: i32,
}

impl World {
    fn from_vec_space(spaces: Vec<Space>, width: i32, height: i32) -> Self {
        Self {
            spaces,
            width,
            height
        }
    }
    fn from_vec_u8(data: Vec<u8>, width: i32, height: i32) -> Self {
        let mut spaces: Vec<Space> = Vec::new();
        for pixel in data.chunks(4) {
            spaces.push(Space::Elem {
                name: String::from(""),
                color: Color::new(pixel[0], pixel[1], pixel[2], pixel[3]),
                state: State::Solid,
                density: 1000
            });
        }
        Self {
            spaces,
            width,
            height
        }
    }
    fn to_vec_u8(&self) -> Vec<u8> {
        let mut image_data: Vec<u8> = Vec::new();
        for space in &self.spaces {
            match space {
                Space::Empty => {
                    image_data.push(245);
                    image_data.push(245);
                    image_data.push(245);
                    image_data.push(255);
                }
                Space::Elem { color, .. } => {
                    image_data.push(color.r);
                    image_data.push(color.g);
                    image_data.push(color.b);
                    image_data.push(color.a);
                }
            }
        }
        image_data
    }
    fn set_space(&mut self, x: i32, y: i32, space: &Space) {
        let index = (x + y * &self.width) as usize;
        if index >= self.spaces.len() {
            return;
        }
        self.spaces[index] = space.clone();
    }
    fn get_space(&self, x: i32, y: i32) -> &Space {
        let index = (x + y * &self.width) as usize;
        if index >= self.spaces.len() {
            return &Space::Empty;
        }
        &self.spaces[index]
    }
}

fn is_displaceable(space_1: &Space, space_2: &Space) -> bool {
    match space_2 {
        Space::Elem { density: space_2_density, .. } => {
            if let Space::Elem { density: space_1_density, .. } = space_1 {
                space_1_density > space_2_density
            } else { false }
        }
        Space::Empty => true
    }
}

fn update_solid(world: &mut World, space: &Space, x: i32, y: i32, width: i32, height: i32) {
    let current_space = world.get_space(x, y);
    if y + 1 < height {
        if *world.get_space(x, y + 1) == Space::Empty {
            world.set_space(x, y, &Space::Empty);
            world.set_space(x, y + 1, &space);
        } else if *world.get_space(x + 1, y + 1) == Space::Empty
            && x + 1 < width
        {
            world.set_space(x, y, &Space::Empty);
            world.set_space(x + 1, y + 1, &space);
        } else if *world.get_space(x - 1, y + 1) == Space::Empty && x > 0 {
            world.set_space(x, y, &Space::Empty);
            world.set_space(x - 1, y + 1, &space);
        } else {
            if let Space::Elem { state: bottom_state, density: bottom_density, .. } = world.get_space(x, y + 1).clone() {
                if let Space::Elem { density: top_density, .. } = *world.get_space(x, y) {
                    if top_density > bottom_density && bottom_state != State::Solid {
                        let top = world.get_space(x, y).clone();
                        let bottom = world.get_space(x, y + 1).clone();
                        world.set_space(x, y, &bottom);
                        world.set_space(x, y + 1, &top);
                    }
                }
            }
        }
    }
}

fn update_liquid(world: &mut World, space: &Space, x: i32, y: i32, width: i32, height: i32) {
    let right = world.get_space(x + 1, y).clone();
    let left = world.get_space(x - 1, y).clone();
    if *world.get_space(x, y + 1) == Space::Empty && y + 1 < height {
        world.set_space(x, y, &Space::Empty);
        world.set_space(x, y + 1, &space);
    } else if is_displaceable(space, &right)
        && x + 1 < width
        && is_displaceable(space, &left)
        && x > 0
    {
        if random_bool(0.5) {
            world.set_space(x, y, &right);
            world.set_space(x + 1, y, &space);
        } else {
            world.set_space(x, y, &left);
            world.set_space(x - 1, y, &space);
        }
    } else if is_displaceable(space, &right) && x + 1 < width {
        world.set_space(x, y, &right);
        world.set_space(x + 1, y, &space);
    } else if is_displaceable(space, &left) && x > 0 {
        world.set_space(x, y, &left);
        world.set_space(x - 1, y, &space);
    } else {
        if let Space::Elem { density: bottom_density, .. } = *world.get_space(x, y + 1) {
            if let Space::Elem { density: top_density, .. } = *world.get_space(x, y) {
                if top_density > bottom_density {
                    let top = world.get_space(x, y).clone();
                    let bottom = world.get_space(x, y + 1).clone();
                    world.set_space(x, y, &bottom);
                    world.set_space(x, y + 1, &top);
                }
            }
        }
    }
}

fn main() {
    let (mut rl, thread) = raylib::init().size(640, 480).title("Hello, World").build();

    rl.set_target_fps(60);

    let scale = 10;
    let mut width = rl.get_screen_width() / scale;
    let mut height = rl.get_screen_height() / scale;
    let text_size = 20;

    let mut img = Image::gen_image_color(width, height, Color::WHITE);
    let mut tex = rl.load_texture_from_image(&thread, &img).unwrap();
    println!("{:?}", img.get_image_data_u8(false).len());
    let mut world: World =
        World::from_vec_space(vec![Space::Empty; (width * height) as usize], width, height);

    let sand: Space = Space::Elem {
        name: String::from("Sand"),
        color: Color::new(225, 225, 175, 255),
        state: State::Solid,
        density: 1600
    };

    let chocolate: Space = Space::Elem {
        name: String::from("Chocolate"),
        color: Color::new(100, 50, 5, 255),
        state: State::Solid,
        density: 1250
    };

    let water: Space = Space::Elem {
        name: String::from("Water"),
        color: Color::new(40, 40, 255, 175),
        state: State::Liquid,
        density: 1000
    };

    let oj: Space = Space::Elem {
        name: String::from("Orange Juice"),
        color: Color::new(255, 125, 20, 175),
        state: State::Liquid,
        density: 1050
    };

    let elements = vec![&sand, &chocolate, &water, &oj];
    let mut selected_element = 0;

    while !rl.window_should_close() {
        let mouse_x = rl.get_mouse_x() / scale;
        let mouse_y = rl.get_mouse_y() / scale;

        if rl.is_window_resized() {
            width = rl.get_screen_width() / scale;
            height = rl.get_screen_height() / scale;
            img = Image::gen_image_color(width, height, Color::WHITE);
            tex = rl.load_texture_from_image(&thread, &img).unwrap();
            world =
                World::from_vec_space(vec![Space::Empty; (width * height) as usize], width, height);
        }

        if rl.is_key_pressed(KeyboardKey::KEY_RIGHT) {
            if selected_element == elements.len() - 1 {
                selected_element = 0;
            } else {
                selected_element += 1;
            }
        } else if rl.is_key_pressed(KeyboardKey::KEY_LEFT) {
            if selected_element == 0 {
                selected_element = elements.len() - 1;
            } else {
                selected_element -= 1;
            }
        }

        if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
            world.set_space(mouse_x, mouse_y, elements[selected_element]);
        } else if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT) {
            world.set_space(mouse_x, mouse_y, &Space::Empty);
        }

        let mut next = world.clone();
        for y in (0..height).rev() {
            for x in 0..width {
                let space = world.get_space(x, y).clone();
                if let Space::Elem { state, .. } = &space {
                    if *state == State::Solid {
                        update_solid(&mut next, &space, x, y, width, height);
                    } else if *state == State::Liquid {
                        update_liquid(&mut next, &space, x, y, width, height);
                    }
                }
            }
        }
        world = next;

        let mut d = rl.begin_drawing(&thread);
        tex.update_texture(&world.to_vec_u8());
        d.draw_texture_ex(
            &tex,
            Vector2::new(0.0, 0.0),
            0.0,
            scale as f32,
            Color::WHITE,
        );


        if let Space::Elem { name, .. } = elements[selected_element] {
            d.draw_text(&format!("< {name} >"), 5, 5, text_size, Color::BLACK);
        }
        if let Space::Elem { name, .. } = world.get_space(mouse_x, mouse_y) {
            d.draw_text(name, 5, height * scale - text_size, text_size, Color::BLACK);
        }
    }
}
