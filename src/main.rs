#![feature(stmt_expr_attributes)]

use bevy::prelude::*;

fn main() {
    let mut app = App::new();
    app_main(&mut app);
    app.run();
}

fn app_main(app: &mut App) {
    //-----------System-----------
    app.add_systems(Startup, systems::set_camera2d);
    app.add_systems(Startup, systems::set_board2048);

    app.add_systems(Update, systems::render_board);

    //-----------Plugin-----------
    app.add_plugins(DefaultPlugins);
}

mod systems {
    use rand::Rng;

    use super::*;

    #[derive(Component)]
    #[require(Camera2d)]
    pub struct MainCamera;
    pub fn set_camera2d(mut commands: Commands) {
        commands.spawn((MainCamera,));
    }

    #[derive(Component)]
    pub struct Board2048 {
        pub board: [u32; 4 * 4],
    }
    #[test]
    pub fn test() {
        let mut board = Board2048::new();
        board.board = [2, 4, 8, 2, 0, 2, 4, 2, 0, 0, 2, 2, 0, 2, 2, 2];
        board.play(Board2048::LEFT);
        println!("{:?}", &board.board[0..4]);
        println!("{:?}", &board.board[4..8]);
        println!("{:?}", &board.board[8..12]);
        println!("{:?}", &board.board[12..16]);
    }
    impl Board2048 {
        pub fn new() -> Self {
            Self { board: [0; 4 * 4] }
        }
        const DOWN: u8 = 2;
        const UP: u8 = 8;
        const LEFT: u8 = 4;
        const RIGHT: u8 = 6;

        pub fn play(&mut self, direction: u8) {
            let col0: Vec<_>;
            let col1: Vec<_>;
            let col2: Vec<_>;
            let col3: Vec<_>;
            #[rustfmt::skip]
            match direction {
                2 => {
                    col0 = self.board.iter().skip(0).step_by(4).map(|v| v as *const u32 as *mut u32).collect();
                    col1 = self.board.iter().skip(1).step_by(4).map(|v| v as *const u32 as *mut u32).collect();
                    col2 = self.board.iter().skip(2).step_by(4).map(|v| v as *const u32 as *mut u32).collect();
                    col3 = self.board.iter().skip(3).step_by(4).map(|v| v as *const u32 as *mut u32).collect();
                }
                8=>{
                    col0 = self.board.iter().skip(0).step_by(4).map(|v| v as *const u32 as *mut u32).rev().collect();
                    col1 = self.board.iter().skip(1).step_by(4).map(|v| v as *const u32 as *mut u32).rev().collect();
                    col2 = self.board.iter().skip(2).step_by(4).map(|v| v as *const u32 as *mut u32).rev().collect();
                    col3 = self.board.iter().skip(3).step_by(4).map(|v| v as *const u32 as *mut u32).rev().collect();
                }
                6=>{
                    col0 = self.board[0..4].iter().map(|v| v as *const u32 as *mut u32).rev().collect();
                    col1 = self.board[4..8].iter().map(|v| v as *const u32 as *mut u32).rev().collect();
                    col2 = self.board[8..12].iter().map(|v| v as *const u32 as *mut u32).rev().collect();
                    col3 = self.board[12..16].iter().map(|v| v as *const u32 as *mut u32).rev().collect();
                }
                4=>{
                    col0 = self.board[0..4].iter().map(|v| v as *const u32 as *mut u32).collect();
                    col1 = self.board[4..8].iter().map(|v| v as *const u32 as *mut u32).collect();
                    col2 = self.board[8..12].iter().map(|v| v as *const u32 as *mut u32).collect();
                    col3 = self.board[12..16].iter().map(|v| v as *const u32 as *mut u32).collect();
                }
                _ => panic!()
            }

            // println!("{:?}",self.board.iter().skip(0).step_by(4).collect::<Vec<_>>());
            let arr = [col0, col1, col2, col3];
            for mut col in arr {
                unsafe {
                    let mut idx = 0;
                    let mut new_line = [0u32; 4];
                    for i in 0..4 {
                        if *col[i] != 0 {
                            new_line[idx] = *col[i];
                            idx += 1;
                        }
                    }
                    for i in 0..3 {
                        if new_line[i] == new_line[i + 1] {
                            new_line[i] = new_line[i + 1] + new_line[i];
                            new_line[i + 1] = 0;
                        }
                    }
                    // println!("{:?}",col.iter().map(|v|**v).collect::<Vec<u32>>());
                    let mut result = [0u32; 4];
                    idx = 0;
                    for &x in new_line.iter() {
                        if x != 0 {
                            result[idx] = x;
                            idx += 1;
                        }
                    }
                    for i in 0..4 {
                        *col[i] = result[i]
                    }
                }
            }
        }
        pub fn gen_block(&mut self) -> usize {
            let mut rng = rand::rng();
            let r = rng.random::<f32>();
            let x = if r < 0.9 { 2 } else { 4 };
            let zero_indices: Vec<usize> = self
                .board
                .iter()
                .enumerate()
                .filter_map(|(i, &v)| if v == 0 { Some(i) } else { None })
                .collect();
            if zero_indices.len() != 0 {
                let idx = rng.random_range(0..zero_indices.len());
                self.board[zero_indices[idx]] = x;
            }
            zero_indices.len()
        }
        pub fn refresh(&mut self) {
            self.board = [0; 4 * 4]
        }
        pub fn color_map(i: u32) -> Color {
            match i {
                2 => Color::srgb(0.73, 0.18, 0.92),
                4 => Color::srgb(0.12, 0.84, 0.36),
                8 => Color::srgb(0.98, 0.65, 0.21),
                16 => Color::srgb(0.44, 0.71, 0.95),
                32 => Color::srgb(0.27, 0.95, 0.68),
                64 => Color::srgb(0.95, 0.32, 0.28),
                128 => Color::srgb(0.15, 0.58, 0.89),
                256 => Color::srgb(0.88, 0.91, 0.24),
                512 => Color::srgb(0.52, 0.16, 0.71),
                1024 => Color::srgb(0.06, 0.74, 0.81),
                2048 => Color::srgb(0.99, 0.48, 0.64),
                _ => BACKGROUND,
            }
        }
    }

    #[derive(Component)]
    pub struct Block {
        id: usize,
    }
    pub const BACKGROUND: Color = Color::srgb(0.25, 0.31, 0.41);

    pub fn set_board2048(mut commands: Commands) {
        commands.spawn((
            Sprite::from_color(BACKGROUND, vec2(45. * 4. + 5., 45. * 4. + 5.)),
            Transform::from_xyz(40. * 2. - 10. - 2.5, 40. * 2. - 10. - 2.5, -1000.),
        ));
        commands.spawn(Board2048::new());

        for i in 0..16usize {
            commands.spawn((
                Sprite::from_color(BACKGROUND, vec2(40., 40.)),
                Transform::from_xyz(45. * (i % 4) as f32, 45. * (i / 4) as f32, 0.),
                Text2d::new(format!("0")),
                TextColor::BLACK,
                Block { id: i },
            ));
        }
    }
    pub fn render_board(
        keys: Res<ButtonInput<KeyCode>>,
        mut board: Query<&mut Board2048>,
        mut blocks: Query<(&mut Block, &mut Text2d, &mut Sprite)>,
    ) {
        let mut board = board.single_mut().unwrap();
        let mut b_press = true;
        if keys.just_pressed(KeyCode::ArrowDown) {
            board.play(Board2048::DOWN);
        } else if keys.just_pressed(KeyCode::ArrowUp) {
            board.play(Board2048::UP);
        } else if keys.just_pressed(KeyCode::ArrowLeft) {
            board.play(Board2048::LEFT);
        } else if keys.just_pressed(KeyCode::ArrowRight) {
            board.play(Board2048::RIGHT);
        } else {
            b_press = false;
        }
        if b_press {
            let a = board.gen_block();

            if a == 0 {
                println!("refresh");
                board.refresh()
            }
            for block in blocks.iter_mut() {
                let (block, mut text, mut sprite) = block;
                let val = board.board[block.id];
                text.0 = format!("{val}");
                sprite.color = Board2048::color_map(val);
            }
        }
    }
}
