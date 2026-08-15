use d9e9::{decode, encode, generate, D9e9Error};

fn main() -> Result<(), D9e9Error> {
    let host_name = String::from("d9e9-example");
    let ext_id = String::from("example-client-1");

    println!("1) generate...");
    let public_key = generate(&host_name, &ext_id)?;
    println!("   public key (base64): {public_key}");

    let plaintext = String::from("salom, maxfiy xabar!");
    println!("2) encode...");
    let ciphertext = encode(&host_name, &ext_id, &public_key, &plaintext)?;
    println!("   ciphertext (base64): {ciphertext}");

    println!("3) decode...");
    let decoded = decode(&host_name, &ext_id, &public_key, &ciphertext)?;
    println!("   decoded: {decoded}");

    assert_eq!(decoded, plaintext);
    println!("OK: roundtrip passed");

    println!("4) error case (empty ext_id)...");
    match generate(&host_name, "") {
        Ok(_) => println!("   unexpected success"),
        Err(D9e9Error::ExternalIdentificationRequired) => {
            println!("   got expected error: external identification is required")
        }
        Err(e) => println!("   unexpected error: {e}"),
    }

    Ok(())
}
