use std::fs;

fn code(file: &str) -> u32{
    let contenu = fs::read_to_string(file).expect("Le fichier n'a pas pu être lu.");
    let mut pos: i32 = 50;
    let mut compteur: u32 = 0;
    for line in contenu.lines() {
        let dir = &line[0..1];
        let offset: i32 = line[1..].parse::<i32>().expect("La chaine n'est pas un i32");
        match dir {
            "R" => pos += offset,
            "L" => pos -= offset,
            &_ => {}
        }
        pos = pos % 100;
        if pos == 0 {
            compteur += 1;
        }
    }
    return compteur;
}

fn main(){
    let compteur = code("inputs/input1");
    println!("{}", compteur);
}
