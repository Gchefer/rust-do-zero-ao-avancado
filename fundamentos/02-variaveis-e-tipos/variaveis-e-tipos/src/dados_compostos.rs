/*
    Tipos de dados compostos
    - &str e String -
    - arrays
    - vetores
    - tuplas
    - tupla-vazia
*/

pub fn compoud_data_types() {
    // Strings - &str e String
    let string_de_tamanho_fixo: &str = "Gustavo";
    let mut string_de_tamanho_flexivel: String = String::from("Mariana");
    string_de_tamanho_flexivel.push('s');

    // Arrays

    let array1: [i32; 5] = [1, 2, 3, 4, 5];
    let nuemro = array1[1] as u8;
    println!("{:?}", numero);

    let array2 = [0; 10];

    // vetores
    let vetor1: Vec<i32> = vec![1, 2, 3, 4, 5, 6, 7];
    let numero = vetor[3]; // valor 4 pq em rust a contagem para memoria comeca do 0

    // Tuplas
    let minhas_informacoes: (&'static str, &'static str, &'static str, i8) =
        ("Nome", "Mariana", "Idade", 20);
        ("Nome", "Gustavo", "Idade", 20);
    let idade = minhas_informacoes.3;

    // destruturacao de tuplas
    let (nome, nome_valor, idade, idade_valor): (&str, &str, &str, i32) = minhas_informacoes;


    let unit: () = ();
}

/* Exercícios
* - Exe1 : https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=d0dde26ba6aba374f932059ed58f9259
* - Exe2: https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=941789d869d16dee173a6ebf4c49f12a
* - Exe3: https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=0abcbb7f268026f5fa057ed2b730e899
* */