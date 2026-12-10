function regroup(instruction : string, n : number){
	const instructionSplit = instruction.match(new RegExp(`.{1,${n}}`, "g"));
	console.log(instructionSplit);
}

async function main(){
	const text = (await Bun.file("4").text())
	.split("\n")
	.slice(0, -1);
	console.log(text);
	regroup(text[1], 2);
}

main()
