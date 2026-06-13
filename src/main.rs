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

fn set_pixel(data: &mut Vec<u8>, width: i32, x: i32, y: i32, color: Color) {
    let index = ((x + y * width) * 4) as usize;
    if index + 3 >= data.len() {
        return;
    }
    data[index] = color.r;
    data[index + 1] = color.g;
    data[index + 2] = color.b;
    data[index + 3] = color.a;
}

fn get_pixel(data: &Vec<u8>, width: i32, x: i32, y: i32) -> Color {
    let index = (((x + y * width) * 4) as usize);
    if index + 3 >= data.len() {
        return Color::BLACK;
    }
    Color::new(
        data[index],
        data[index + 1],
        data[index + 2],
        data[index + 3],
    )
}

fn main() {
    let (mut rl, thread) = raylib::init().size(640, 480).title("Hello, World").build();

    rl.set_target_fps(60);

    let scale = 10;
    let mut width = rl.get_screen_width() / scale;
    let mut height = rl.get_screen_height() / scale;

    let mut img = Image::gen_image_color(width, height, Color::RAYWHITE);
    let mut tex = rl.load_texture_from_image(&thread, &img).unwrap();
    println!("{:?}", img.get_image_data_u8(false).len());
    let mut img_data: Vec<u8> = img.get_image_data_u8(false);

    while !rl.window_should_close() {
        if rl.is_window_resized() {
            width = rl.get_screen_width() / scale;
            height = rl.get_screen_height() / scale;
            img = Image::gen_image_color(width, height, Color::RAYWHITE);
            tex = rl.load_texture_from_image(&thread, &img).unwrap();
            img_data = img.get_image_data_u8(false);
        }

        if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
            set_pixel(
                &mut img_data,
                width,
                rl.get_mouse_x() / scale,
                rl.get_mouse_y() / scale,
                Color::BLACK,
            );
        }

        for y in (0..height).rev() {
            for x in 0..width {
                if get_pixel(&img_data, width, x, y) == Color::BLACK {
                    if y + 1 < height {
                        if get_pixel(&img_data, width, x, y + 1) != Color::BLACK {
                            set_pixel(&mut img_data, width, x, y, Color::RAYWHITE);
                            set_pixel(&mut img_data, width, x, y + 1, Color::BLACK);
                        } else if get_pixel(&img_data, width, x + 1, y + 1) != Color::BLACK
                            && x + 1 < width
                        {
                            set_pixel(&mut img_data, width, x, y, Color::RAYWHITE);
                            set_pixel(&mut img_data, width, x + 1, y, Color::BLACK);
                        } else if get_pixel(&img_data, width, x - 1, y + 1) != Color::BLACK
                            && x - 1 > 0
                        {
                            set_pixel(&mut img_data, width, x, y, Color::RAYWHITE);
                            set_pixel(&mut img_data, width, x - 1, y + 1, Color::BLACK);
                        }
                    }
                }
            }
        }

        let mut d = rl.begin_drawing(&thread);

        tex.update_texture(&img_data);

        d.draw_texture_ex(
            &tex,
            Vector2::new(0.0, 0.0),
            0.0,
            scale as f32,
            Color::WHITE,
        );
    }
}
