use std::fs;

fn voltage_twelve_batteries(batteries_bank: &mut Vec<u64>, batteries_nb: usize) -> u64{
    if batteries_nb == 0{
        return 0;
    }
    let mut max_battery = 0;
    let mut max_battery_index = 0;
    for i in 0..batteries_bank.len()-(batteries_nb - 1){
        if batteries_bank[i] > max_battery{
            max_battery = batteries_bank[i];
            max_battery_index = i;
        }
    }
    return max_battery * 10_u64.pow(batteries_nb as u32 - 1) + voltage_twelve_batteries(&mut batteries_bank.split_off(max_battery_index + 1), batteries_nb - 1);
}

fn maximum_joltage(input: String, batteries_nb: usize) -> u64{
    let contenu = fs::read_to_string(input).expect("Le fichier n'a pas pu être lu.");
    let mut sum = 0;
    for line in contenu.lines(){
        let mut batteries_bank: Vec<u64> = line.chars().map(|x| String::from(x).parse::<u64>().expect("La chaine n'est pas numérique.")).collect();
        sum += voltage_twelve_batteries(&mut batteries_bank, batteries_nb);
    }
    return sum;
}

fn main(){
    let res = maximum_joltage(String::from("inputs/input3"), 2);
    println!("Première partie : {}", res);
    let res = maximum_joltage(String::from("inputs/input3"), 12);
    println!("Deuxième partie : {}", res);
}
