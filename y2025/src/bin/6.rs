use std::fs;

fn first(){
    let contenu = fs::read_to_string("inputs/input6").expect("Impossible de lire le fichier.");
    let lines: Vec<&str> = contenu.lines().collect();
    let mut operands: Vec<Vec<u64>> = Vec::new();
    let mut sum: u64 = 0;
    for i in 0..lines.len()-1{
        operands.push(lines[i].split_whitespace().map(|x| x.parse::<u64>().expect("La chaine n'est pas numérique.")).collect());
    }
    let operators: Vec<&str> = lines[lines.len()-1].split_whitespace().collect();
    for i in 0..operators.len(){
        let mut count;
        match operators[i]{
            "*" => {count = 1; let _ = operands.iter().for_each(|x| count *= x[i]);},
            _ => {count = 0; let _ = operands.iter().for_each(|x| count += x[i]);},
        }
        sum += count;
    }
    println!("Première partie : {}", sum);
}

fn second(){
    let contenu = fs::read_to_string("inputs/input6").expect("Impossible de lire le fichier.");
    let lines: Vec<&str> = contenu.lines().collect();
    let operands_raw: Vec<Vec<char>> = lines[..lines.len()].iter().map(|x| x.chars().collect()).collect();
    let mut operands: Vec<Vec<u64>> = Vec::new();
    operands.push(Vec::new());
    let mut number: String = String::new();
    let mut k = 0;
    for i in 0..lines[0].len(){
        for j in 0..lines.len(){
            if operands_raw[j][i] >= '0' && operands_raw[j][i] <= '9'{
                number.push(operands_raw[j][i]);
            }
        }
        if number.len() != 0{
            operands[k].push(number.parse::<u64>().expect("La chaine n'a pas pu être convertie."));
            number = String::new();
        }
        else{
            operands.push(Vec::new());
            k += 1;
        }
    }
    let mut sum: u64 = 0;
    let operators: Vec<&str> = lines[lines.len()-1].split_whitespace().collect();
    for i in 0..operators.len(){
        let mut count;
        match operators[i]{
            "*" => {count = 1; let _ = operands[i].iter().for_each(|x| count *= x);},
            _ => {count = 0; let _ = operands[i].iter().for_each(|x| count += x);},
        }
        sum += count;
    }
    println!("Deuxième partie : {:?}", sum);
}

fn main(){
    first();
    second();
}
