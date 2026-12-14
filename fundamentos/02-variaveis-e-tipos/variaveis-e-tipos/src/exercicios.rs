// Problema 1: Conserte o código abaixo
fn main() {
    let minha_idade: u8 = 18;
    println!("Minha idade é: {}", minha_idade); // não altere esta linha
}

// Problema 2: Conserte o código abaixo

fn main() {
    let a1 = 40;
    let a2;
    let a2 = a1 - 2; // não modifique esta linha
    println!("a1 é: {} e a2 é: {}", a1, a2);
}

// Problema 3: Não execute o código e responda mentalmente se o 
// código abaixo irá compilar

fn main() {
    let mut a1 = 40; // variavale mutavel
    let a2; //a2 variavel fixa
    a1 = a1 * 3; // a1= a1*3 sim por ser mutavel sera alterada para 40*3 =120
    a2 = a1 - 2; // a2 = 120-118
    println!("a1 é: {} e a2 é: {}", a1, a2); 
}

//sim ira compilar

// Problema 1: Conserte o código abaixo atribuindo o tipo correto

fn main() {
    let n1: i8;
    n1 = -1;
    println!("n1 é {n1}");
}

// Problema 2: Compile o programa apenas alterando o tipo da variavel

fn main() {
    let pi: f32;
    pi = 3.14159; // este valor representa o pi
    println!("pi é {pi}");
}

// Problema 3: Substitua o valor do tipo para corresponder ao valor correto

fn main() {
    let a: i32 = -29;
    let b: i32 = 170;
    let nome: &str = "Fernando";
    println!("nome é {} e a x b é: {}", nome, a * b);
}