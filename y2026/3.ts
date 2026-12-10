async function main(){
	const map : number[][] = (await Bun.file("3").text())
	.split("\n")
	.slice(0, -1)
	.map((ligne) : number[] => ligne
		.split("")
		.map((carre) => {
			switch(carre){
				case "#":
					return 1;
				default:
					return 0;
			}
		})
	)
	let res_1 = 0;
	let res_2 = 0;
	for(let i = 0; i < map.length - 1; i++){
		for(let j = 0; j < map[0].length - 1; j++){
			if(map[i][j]){
				for(let k = 1; k < Math.min(map.length-i, map[0].length-j); k++){
					if(map[i + k][j] && map[i][j + k] && map[i + k][j + k]){
						res_1++;
					}
				}
				for(let k = 0; k < Math.min(map.length-i); k++){
					for(let l = 1; l < Math.min(map[0].length-j, map.length -k -i); l++){
						if(map[i+k][j+l] && map[i+k+l][j+l-k] && map[i+l][j-k]){
							res_2++;
						}
					}
				}
			}
		}
	}
	console.log(res_1);
	console.log(res_2);
}

main();
