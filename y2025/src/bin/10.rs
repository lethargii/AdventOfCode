use std::fs;

fn main(){
    let contenu = fs::read_to_string("inputs/input10").expect("Le fichier n'a pas pu être lu.");
    for line_raw in contenu.lines(){
        let line : Vec<&str> = line_raw.split(' ').collect();
        let light_diagram : Vec<u16> = line[0][1..line[0].len()-1].chars().map(|x| match x{'#' => 1, _ => 0}).collect();
        let mut buttons : Vec<Vec<u16>> = Vec::new();
        for i in 1..line.len()-1{
            buttons.push(Vec::new());
            line[i][1..line[i].len()-1].split(',').for_each(|x| buttons[i].push(x.parse::<u16>().expect("La chaine n'est pas numérique.")));
        }
        let joltage_requirements : Vec<u16> = line[line.len()-1][1..line[line.len()-1].len()-1].split(',').map(|x| x.parse::<u16>().expect("La chaine n'est pas numérique.")).collect();
    }
}
