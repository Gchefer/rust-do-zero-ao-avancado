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
    let (nome: &'static str, nome_valor: &'static str, idade:  &'static str, idade_valor: 18) = minhas_informacoes;

    let unit: () = ();
}
