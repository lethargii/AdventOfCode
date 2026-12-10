use std::fs;
use sdl3::pixels::Color;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::rect::Rect;
use std::time::Duration;

fn accessible_roll(i: usize, j: usize, matrix: &mut Vec<Vec<i64>>) -> bool{
    let mut count = 0;
    for k in (0.max(i as isize -1) as usize)..=(matrix.len()-1).min(i+1){
        for l in (0.max(j as isize -1) as usize)..=(matrix[0].len()-1).min(j+1){
            if k != i || l != j{
                if matrix[k][l] == -1 || matrix[k][l] == 4{
                    count += 1;
                    if count == 4{
                        return false;
                    }
                }
            }
        }
    }
    matrix[i][j] = 4;
    return true;
}

fn remove_rolls(matrix: &mut Vec<Vec<i64>>) -> u64{
    let mut count = 0;
    for i in 0..matrix.len(){
        for j in 0..matrix[0].len(){
            if matrix[i][j] == -1 && accessible_roll(i, j, matrix){
                count += 1;
            }
        }
    }
    for i in 0..matrix.len(){
        for j in 0..matrix[0].len(){
            if matrix[i][j] == 4{
                matrix[i][j] = 0;
            }
        }
    }
    return count;
}

fn main(){
    let contenu = fs::read_to_string("inputs/input4").expect("Le fichier n'a pas pu être lu.");
    let mut matrix: Vec<Vec<i64>> = contenu.lines().map(|line| line.chars().map(|c| match c{'@' => -1, _ => 0,}).collect()).collect();
    let mut count_total = remove_rolls(&mut matrix);
    let mut count = count_total;
    println!("Première partie : {}", count);
    while count != 0{
        count = remove_rolls(&mut matrix);
        count_total += count;
    }
    println!("Deuxième partie : {}", count_total);
    let sdl_context = sdl3::init().expect("Je sais pas.");
    let video = sdl_context.video().expect("Je sais pas.");
    let window = video.window("AoC - Day 4", 945, 945).position_centered().build().map_err(|e| e.to_string()).expect("Je sais pas.");
    let mut canvas = window.into_canvas();
    let mut event_pump = sdl_context.event_pump().expect("Je sais pas.");

    let mut matrix: Vec<Vec<i64>> = contenu.lines().map(|line| line.chars().map(|c| match c{'@' => -1, _ => 0,}).collect()).collect();
    let mut all_matrix: Vec<Vec<Vec<i64>>> = Vec::new();
    all_matrix.push(matrix.clone());
    let mut rolls = remove_rolls(&mut matrix);
    all_matrix.push(matrix.clone());
    while rolls != 0{
        rolls = remove_rolls(&mut matrix);
        all_matrix.push(matrix.clone());
    }
    let mut k = 0;
    let mut forward = true;
    'boucle: loop{
        canvas.set_draw_color(Color::RGB(15, 15, 35));
        canvas.clear();
        canvas.set_draw_color(Color::RGB(255, 255, 255));
        for i in 0..all_matrix[k].len(){
            for j in 0..all_matrix[k].len(){
                if all_matrix[k][i][j] == -1{
                    let _ = canvas.fill_rect(Rect::new(i as i32 *7 + 1, j as i32 *7 + 1, 5, 5));
                }
            }
        }
        canvas.present();
        for event in event_pump.poll_iter(){
            match event{
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {break 'boucle;},
                _ => {},
            }
        }
        if (forward && k == all_matrix.len()-1) || (!forward && k == 0){
            forward = !forward;
        }
        if forward{
            k += 1;
        }
        else{
            k -= 1;
        }
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32/30));
    }

}
