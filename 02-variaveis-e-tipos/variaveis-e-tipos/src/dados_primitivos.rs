/*
    tipos de basicos
    - integers
    - floats
    - chars
    - boolean
*/

pub fn data_types() {
    // unsigned integers
    let unsigned_num: u8 = 5; //u8, u16, u32, u64, u128

    // signed integers
    let signed_num: i8 = 10; // i8, i16, i32, i64, i128 

    // Floats
    let floating_num: f32 = 14.0; // f32, f64 - f64 padrao

    // tipo de alocação para inteiros baseado na arquitetura

    let arch1: isize = 5;
    let arch2: isize = 8;

    //chars
    let caractere: char = '2'; //pode colocar um unico caractere, como letras, numeros, simboloso e ate emojis.

    //boolean
    let a: bool = true;
    let b: bool = false;

    //Alias
    type Idade = u8;
    let idade_antonio: Idade = 18;

    //conversao de tipos de dados
    let a: i32 = 10;
    let b = a as f64; // trocado de i32 para f64
}
