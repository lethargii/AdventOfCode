use std::fs;

fn ingredient_spoiled(ranges: &Vec<(u64, u64)>, ingredient: u64) -> bool{
    for range in ranges.iter(){
        if (range.0..=range.1).contains(&ingredient){
            return false;
        }
    }
    return true;
}

fn main(){
    let contenu = fs::read_to_string("inputs/input5").expect("Le fichier n'a pas pu être lu.");
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut is_range = true;
    let mut count_fresh = 0;
    let mut count_total_fresh = 0;
    for line in contenu.lines(){
        if is_range{
            if line.is_empty(){
                is_range = false;
            }
            else{
                let range: Vec<u64> = line.split('-').map(|x| x.parse::<u64>().expect("La chaine n'est pas numérique.")).collect();
                ranges.push((range[0], range[1]));
            }
        }
        else{
            let ingredient: u64 = line.parse::<u64>().expect("La chaine n'est pas numérique.");
            if !ingredient_spoiled(&ranges, ingredient){
                count_fresh += 1;
            }
        }
    }
    ranges.sort();
    let mut range: (u64, u64) = (ranges[0].0, ranges[0].1);
    let mut i = 1;
    while i < ranges.len(){
        if range.1 >= ranges[i].0{
            if range.1 < ranges[i].1{
                range.1 = ranges[i].1;
            }
        }
        else{
            count_total_fresh += range.1 - range.0 + 1;
            range.0 = ranges[i].0;
            range.1 = ranges[i].1;
        }
        i += 1;
    }
    count_total_fresh += range.1 - range.0 + 1;
    //Calculer le total des ranges
    println!("Première partie : {}", count_fresh);
    println!("Deuxième partie : {}", count_total_fresh);
}
