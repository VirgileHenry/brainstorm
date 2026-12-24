//! Run a single card through preprocess, the lexer and the parser.
//!
//! Usage: `cargo run --bin debug -- "<card name>" "<oracle text>"`
//! With no arguments, falls back to the example below.

const DEFAULT_CARD_NAME: &str = "Pinpoint Avalanche";
const DEFAULT_ORACLE_TEXT: &str = "Whenever this creature deals damage, draw two cards.";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    let (card_name, oracle_text) = match args.as_slice() {
        [_bin] => (DEFAULT_CARD_NAME.to_string(), DEFAULT_ORACLE_TEXT.to_string()),
        [_bin, card_name, oracle_text] => (card_name.clone(), oracle_text.clone()),
        _other => exit_with_usage(),
    };

    let preprocessed = boseiju_lexer::preprocess(&card_name, &oracle_text);
    let tokens = boseiju_lexer::lex(&preprocessed)?;
    let res = boseiju_parser::parse_ability_tree(&tokens);
    let success = res.is_ok();

    println!("Parsing successefull: {success}");
    println!();
    println!("card name: {card_name:?}");
    println!("oracle text: {oracle_text:?}");
    println!("preprocessed: {preprocessed:?}");
    println!("tokens: {tokens:?}");
    println!();

    match res {
        Ok(abilities) => abilities.display_from_root(&mut std::io::stdout(), "").unwrap(),
        Err(e) => println!("Error: {e}"),
    }

    Ok(())
}

fn exit_with_usage() -> ! {
    eprintln!("Usage: debug [\"<card name>\" \"<oracle text>\"]");
    std::process::exit(-1);
}
