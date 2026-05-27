use wasm_bindgen::prelude::*;
use aes_gcm::{Aes256Gcm, Nonce};
use aes_gcm::Key;
use aes_gcm::aead::{Aead, KeyInit};
use rand::{rngs::OsRng, RngCore};
use serde::{Serialize, Deserialize};
use serde_json;
use argon2::{Argon2, Params};

const NONCE_LEN: usize = 12;
const SALT_LEN: usize = 16;

#[derive(Serialize, Deserialize)]
struct FileMetadata {
    filename: String,
    mime_type: String,
}

// Derive a 32-byte key using Argon2id
fn derive_key(password: &str, salt: &[u8]) -> [u8; 32] {
    let params = Params::new(32, 2, 1, None).expect("invalid Argon2 params");
    let argon2 = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);

    let mut key = [0u8; 32];
    argon2.hash_password_into(password.as_bytes(), salt, &mut key).expect("argon2 failed");
    key
}

#[wasm_bindgen]
pub fn encrypt_file(data: &[u8], password: &str, filename: &str, mime_type: &str) -> Vec<u8> {
    // Generate random salt
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);

    // Derive key
    let key_bytes = derive_key(password, &salt);
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);


    // Random nonce
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    // Metadata
    let metadata = FileMetadata {
        filename: filename.to_string(),
        mime_type: mime_type.to_string(),
    };
    let metadata_json = serde_json::to_vec(&metadata).unwrap();
    let metadata_len = (metadata_json.len() as u32).to_be_bytes();

    // Encrypt
    let ciphertext = cipher.encrypt(nonce, data).expect("encryption failed");

    // Layout: [salt][nonce][metadata_len][metadata_json][ciphertext]
    [
        &salt[..],
        &nonce_bytes[..],
        &metadata_len[..],
        &metadata_json[..],
        &ciphertext[..],
    ].concat()
}

#[wasm_bindgen]
pub fn decrypt_file(data: &[u8], password: &str) -> Result<js_sys::Object, JsValue> {
    if data.len() < SALT_LEN + NONCE_LEN + 4 {
        return Err(JsValue::from_str("Invalid encrypted data"));
    }

    let salt = &data[..SALT_LEN];
    let nonce_bytes = &data[SALT_LEN..SALT_LEN+NONCE_LEN];
    let metadata_len_bytes = &data[SALT_LEN+NONCE_LEN..SALT_LEN+NONCE_LEN+4];
    let metadata_len = u32::from_be_bytes(metadata_len_bytes.try_into().unwrap()) as usize;

    let metadata_start = SALT_LEN + NONCE_LEN + 4;
    let metadata_end = metadata_start + metadata_len;
    let metadata_json = &data[metadata_start..metadata_end];
    let metadata: FileMetadata = serde_json::from_slice(metadata_json).unwrap();

    let ciphertext = &data[metadata_end..];

    let key_bytes = derive_key(password, salt);
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);

    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher.decrypt(nonce, ciphertext).map_err(|_| JsValue::from_str("Decryption failed"))?;

    let result = js_sys::Object::new();
    js_sys::Reflect::set(&result, &JsValue::from_str("filename"), &JsValue::from_str(&metadata.filename))?;
    js_sys::Reflect::set(&result, &JsValue::from_str("mime_type"), &JsValue::from_str(&metadata.mime_type))?;
    let u8arr = js_sys::Uint8Array::from(&plaintext[..]);
    js_sys::Reflect::set(&result, &JsValue::from_str("data"), &u8arr)?;
    Ok(result)
}