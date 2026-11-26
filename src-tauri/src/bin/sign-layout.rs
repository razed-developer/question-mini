use ed25519_dalek::{Signer, SigningKey};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 4 { return Err("Usage: sign-layout PRIVATE_RAW_KEY PACKAGE_JSON OUTPUT_ENVELOPE".into()); }
    let secret: [u8;32] = std::fs::read(&args[1])?.try_into().map_err(|_| "Expected 32-byte raw private key")?;
    let key = SigningKey::from_bytes(&secret);
    let package = std::fs::read_to_string(&args[2])?;
    if package.len() > 65536 { return Err("Package too large".into()); }
    let parsed: serde_json::Value = serde_json::from_str(&package)?;
    if parsed["schema"].as_u64() != Some(1) || !parsed["version"].as_u64().is_some_and(|v| v > 0 && v <= u32::MAX as u64) || !parsed["css"].as_str().is_some_and(|s| !s.trim().is_empty()) { return Err("Invalid package".into()); }
    let signature = key.sign(package.as_bytes()).to_bytes();
    let envelope = serde_json::json!({"package":package,"signature":signature.to_vec()});
    let output = std::fs::OpenOptions::new().write(true).create_new(true).open(&args[3])?;
    serde_json::to_writer(output, &envelope)?;
    println!("Public key: {}", key.verifying_key().to_bytes().iter().map(|b| format!("{b:02x}")).collect::<String>());
    Ok(())
}
