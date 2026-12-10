use std::fs;
use sdl3::pixels::Color;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::rect::Rect;
use std::time::Duration;

fn main(){
    let contenu = fs::read_to_string("inputs/inputt").expect("Le fichier n'a pas pu être lu.");
    let mut lines: Vec<Vec<i64>> = contenu.lines().map(|line| line.chars().map(|x| match x{'S' => -2, '^' => -1, _ => 0}).collect()).collect();
    let mut count = 0;
    for i in 0..lines.len()-1{
        for j in 1..lines[0].len()-1{
            match lines[i][j]{
                -2 => lines[i+1][j] = 1,
                -1 => {},
                0 => {},
                _ => {
                    match lines[i+1][j]{
                        -1 => {lines[i+1][j-1] += lines[i][j]; lines[i+1][j+1] += lines[i][j]; count += 1},
                        _ => lines[i+1][j] += lines[i][j],
                    }
                },
            }
        }
    }
    let mut count_quantum = 0;
    lines[lines.len()-1].iter().for_each(|x| count_quantum += x);
    println!("Première partie : {}", count);
    println!("Deuxième partie : {}", count_quantum + 2);
    let sdl_context = sdl3::init().expect("Erreur !");
    let video = sdl_context.video().expect("Erreur !");
    let window = video.window("AoC - Day 7", 1080, 720).position_centered().build().map_err(|e| e.to_string()).expect("Erreur !");
    let mut canvas = window.into_canvas();
    let mut event_pump = sdl_context.event_pump().expect("Erreur !");
    'boucle: loop{
        canvas.set_draw_color(Color::RGB(15, 15, 35));
        canvas.clear();
        canvas.present();
        for event in event_pump.poll_iter(){
            match event{
                Event::Quit { .. } | Event::KeyDown { keycode : Some(Keycode::Escape), .. } => {break 'boucle;},
                _ => {},
            }
        }
        ::std::thread::sleep(Duration::new(0, 1_000_000_000_u32/60));
    }
}
