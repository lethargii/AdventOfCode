use std::fs;

fn distance(coordinates1 : & Vec<i64>, coordinates2 : & Vec<i64>) -> i64{
    return (coordinates1[0] - coordinates2[0]).pow(2) + (coordinates1[1] - coordinates2[1]).pow(2) + (coordinates1[2] - coordinates2[2]).pow(2);
}

fn all_distances(junction_boxes : & Vec<Vec<i64>>) -> Vec<(i64, usize, usize)>{
    let mut distances = Vec::new();
    for i in 0..junction_boxes.len(){
        for j in (i+1)..junction_boxes.len(){
            distances.push((distance(&junction_boxes[i], &junction_boxes[j]), i, j));
        }
    }
    distances.sort_by_key(|distance| distance.0);
    return distances;
}

fn main(){
    let contenu = fs::read_to_string("inputs/input8").expect("Le fichier n'a pas pu être lu.");
    let mut junction_boxes : Vec<Vec<i64>> = contenu
        .lines()
        .map(|junction_box_raw| junction_box_raw
            .split(',')
            .map(|coordonate_raw| coordonate_raw.parse::<i64>().expect("La chaine n'est pas numérique.")).collect()).collect();
    junction_boxes.sort();
    let distances = all_distances(&junction_boxes);
    let mut circuits : Vec<Vec<usize>> = Vec::new();
    let mut nb_circuits = 0;
    for i in 0..junction_boxes.len(){
        let mut added = false;
        for circuit in &mut circuits{
            if circuit.contains(&distances[i].1){
                circuit.push(distances[i].2);
                added = true;
                break;
            }
            else if circuit.contains(&distances[i].2){
                circuit.push(distances[i].1);
                added = true;
                break;
            }
        }
        if !added{
            circuits.push(Vec::new());
            circuits[nb_circuits].push(distances[i].1);
            circuits[nb_circuits].push(distances[i].2);
            nb_circuits += 1;
        }
    }
    println!("{:?}", distances);
}
