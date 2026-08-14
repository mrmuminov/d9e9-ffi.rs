use d9e9::{decode, encode, generate};

fn main() -> Result<(), d9e9::FfiError> {
    let host_name = "d9e9-example";
    let ext_id = "example-client-1";

    println!("1) generate...");
    let public_key = generate(host_name, ext_id)?;
    println!("   public key (base64): {public_key}");

    let plaintext = "salom, maxfiy xabar!";
    println!("2) encode...");
    let ciphertext = encode(host_name, ext_id, &public_key, plaintext)?;
    println!("   ciphertext (base64): {ciphertext}");

    println!("3) decode...");
    let decoded = decode(host_name, ext_id, &public_key, &ciphertext)?;
    println!("   decoded: {decoded}");

    assert_eq!(decoded, plaintext);
    println!("OK: roundtrip passed");

    println!("4) error case (empty ext_id)...");
    match generate(host_name, "") {
        Ok(_) => println!("   unexpected success"),
        Err(e) => println!("   got expected error: code={}, message={e}", e.code),
    }

    Ok(())
}