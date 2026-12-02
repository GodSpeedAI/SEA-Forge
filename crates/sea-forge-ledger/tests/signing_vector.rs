use sea_forge_ledger::signing::{
    load_or_create_signing_key, load_verifying_key, sign_bytes, verify_signature, SigningKey,
};

#[test]
fn rfc8032_empty_message_key_and_signature_are_stable() {
    let seed: [u8; 32] =
        hex::decode("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
            .unwrap()
            .try_into()
            .unwrap();
    let key = SigningKey::from_bytes(&seed);
    assert_eq!(
        hex::encode(key.verifying_key().to_bytes()),
        "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a"
    );
    let signature = "ed25519:5VZDAMNgrHKQhuLMgG6CioSHfx645dl02HPgZSJJAVVfuIIVkKM7rMYeOXAc+bRr0lv18FlbviRlUUFDjnoQCw==";
    assert_eq!(sign_bytes(&key, b""), signature);
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("vector.key"), seed).unwrap();
    let loaded_signer = load_or_create_signing_key(dir.path(), "vector").unwrap();
    assert_eq!(std::fs::read(dir.path().join("vector.key")).unwrap(), seed);
    assert_eq!(sign_bytes(&loaded_signer, b""), signature);
    let loaded = load_verifying_key(dir.path(), "vector").unwrap();
    verify_signature(&loaded, b"", signature).unwrap();
    assert!(verify_signature(&loaded, b"different", signature).is_err());
}
