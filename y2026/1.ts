type Count = {
	[ n : string ] : number;
};
async function main(){
	let dico : Count = {};
	const text = await Bun.file("1").text();
	text.split("\n").forEach((value) => {
		if(value != "")
		if(Object.hasOwn(dico, value)){
			dico[value]++;
		} else{
			dico[value] = 1;
		}
	})
	const values = Object.keys(dico)
	.map((key) : [string, number] => [key, dico[key]]);
	const res_1 = values
	.sort(([_key1, value1] : [string, number], [_key2, value2] : [string, number]) => value2 - value1)
	.slice(0, 3)
	.map(([key, _value]) => parseInt(key))
	.reduce((value1, value2) => value1 * value2, 1);
	const res_2 = values
	.sort(([_key1, value1] : [string, number], [_key2, value2] : [string, number]) => value1 - value2)
	.slice(0, 3)
	.map(([key, _value]) => parseInt(key))
	.reduce((value1, value2) => value1 * value2, 1);
	console.log(res_1);
	console.log(res_2);
}

main()
