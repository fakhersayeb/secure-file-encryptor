# 🔐 Secure File Encryptor

A fast and secure browser-based file encryption tool built with **Rust**, **WebAssembly (WASM)**, **HTML**, and **JavaScript**.

This application allows users to encrypt and decrypt files directly in the browser with a clean modern interface and no server-side processing.

---

## ✨ Features

- 🔒 Secure file encryption
- 🔓 File decryption support
- ⚡ High performance using Rust + WebAssembly
- 🌐 Runs entirely in the browser
- 📂 Drag & drop file upload
- 📈 Real-time progress bar
- 🎨 Modern responsive UI
- 🔑 Password-based encryption

---

## 📸 Screenshot

<p align="center">
  <img src="screenshots/app.PNG" width="900" alt="Secure File Encryptor Screenshot">
</p>

---

## 🛠️ Technologies Used

| Technology | Purpose |
|------------|----------|
| Rust | Core encryption logic |
| WebAssembly (WASM) | Browser execution |
| HTML5 | Structure |
| CSS3 | Styling |
| JavaScript | UI interactions |

---

## 🚀 How It Works

1. Select or drag a file into the application
2. Enter a secure password
3. Click **Encrypt** to secure the file
4. Click **Decrypt** to restore encrypted files
5. Download the processed file

---

## 📁 Project Structure

```plaintext
encryptanddecryptfiles/
│
├── src/
├── pkg/
├── target/
├── index.html
├── Cargo.toml
├── Cargo.lock
├── .gitignore
└── README.md
```

---

## ⚙️ Installation & Run

### Clone the repository

```bash
git clone https://github.com/fakhersayeb/encryptanddecryptfiles.git
```

### Open the project

```bash
cd encryptanddecryptfiles
```

### Install wasm-pack

```bash
cargo install wasm-pack
```

### Build the WASM package

```bash
wasm-pack build --target web
```

### Run local server

Using Python:

```bash
python -m http.server 8000
```

Open in browser:

```plaintext
http://localhost:8000
```

---

## 🔒 Security Notes

- Encryption and decryption happen locally in the browser
- Files are never uploaded to a server
- Passwords are not stored
- Powered by Rust memory safety

---

## 🔮 Future Improvements

- [ ] AES-256 support
- [ ] Multiple file encryption
- [ ] File compression
- [ ] Drag & drop animations
- [ ] Dark/Light theme
- [ ] Mobile optimization
- [ ] Folder encryption

---

## 👨‍💻 Author

**Fakher Sayeb**

Software Engineer | Web & Multimedia Developer

Portfolio:  
https://portfolio-seven-eosin-20.vercel.app

---

## ⭐ Support

If you like this project, consider giving it a ⭐ on GitHub.