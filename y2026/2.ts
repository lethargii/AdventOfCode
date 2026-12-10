const alpha : {
		[ s : string ] : number,
	} = {
		"r" : 0,
		"o" : 1,
		"y" : 2,
		"g" : 3,
		"b" : 4,
		"v" : 5,
	};

function dist(text : string) : number{
	let pos = 0;
	let res_1 = 0;
	text
	.split("")
	.map((char) => alpha[char])
	.forEach((n) => {
		pos = (pos + 1) % 6;
		res_1++;
		if(n < pos){
			res_1 += 6 - pos;
			pos = 0;
		}
		res_1 += n - pos;
		pos = n;
	})
	return res_1;
}

async function main(){
	let alphaCount : {
		[ s : string ] : number,
	} = {
		"r" : 0,
		"v" : 0,
		"b" : 0,
		"g" : 0,
		"y" : 0,
		"o" : 0,
		}
	const text_1 = (await Bun.file("2").text())
	.split("\n")[0];
	text_1
	.split("")
	.forEach((char : string) => {
		alphaCount[char]++;
	});
	const text_2 = Object.keys(alphaCount)
	.map((key) : string => key.repeat(alphaCount[key]))
	.join("");
	let res_1 = dist(text_1);
	const res_2 = dist(text_2);
	console.log(res_1);
	console.log(res_2);
	console.log(text_2);
}
main()
