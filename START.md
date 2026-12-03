# Server starten

Zwei Terminals, erst Backend, dann Frontend

Backend (http://127.0.0.1:3000)
cargo run -p backend

Frontend (http://127.0.0.1:8000)
dx serve --package frontend --web

Voraussetzung: .env im Root mit DATABASE_URL (Vorlage: .env.example).

Dioxus-CLI einmalig installieren: cargo install dioxus-cli --version "^0.7" --locked