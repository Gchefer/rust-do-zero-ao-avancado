// Variaveis
/* Variaveis */

mod dados_compostos;
mod dados_primitivos;
mod funcoes;

fn main() {
    dados_compostos::compound_data_types();
    dados_primitivos::data_types();
    funcoes::principal();
    let mut x: i32 = 10; // signed com sinal, aceita numeros positivos, negativos e zero.
    let y: u32 = 8; //unsigned sem sinal, aceita apenas numero positivos e zero sem possibilidade de numeros negativos, se fosse -8 daria erro de compilacao 
    let z: f64 = 3.1415; // float 

    let name: String = String::from("Gustavo");
    let _name2: &str = "Gustavo";
    let _gabriel = "Gabriel"; //underline desabilita a variavel. compilador do rust notifica um warning se essa variavel nao tiver utilidade  
    println!("x é: {x}, y é {y}, z é {z}");
    //mutabilidade
    x = 11; // na variavel x foi adicionado a palavra "mut" antes para a variavel virar mutavel, pode variar e sofrer transformacoes ao longo do tempo.
    println!("x agora é {x}");

    println!("nome é: {name}");
    {
        // escopo que muda o nome para mariana
        let name = "Mariana";
        let base_calculo = 2; // base calculo funciona apenas no escopo pois a variavel funciona aqui
        println!("nome é {name}");
        x = 1000 * base_calculo; // ja o X ira aparecer o retorno na main pois a variavel foi inicialmente citada na main
    }

    // retorna o escopo a função main
    //println!("base calculo é: {}", base_calculo); // esse codigo ira quebrar pois base_calculo esta apenas definido no escopo
    println!("x é: {x}");
    println!("nome é {name}");

    let _idade = 37;
    //idade = 16; nao conseguirei mudar o valor em razao da mutabilidadde
    let idade = 16;
    println!("idade é: {idade}");

    //constantes
    const TENTATIVAS: i8 = 10;
    println!("TENTATIVAS é: {TENTATIVAS}"); // em constante é obrigatorio definir tipo primitivo diferente de variavel

    //char
    let primeira_letra: char = 'a';
    println!("primeira letra do alfabeto é: {primeira_letra}");
}
