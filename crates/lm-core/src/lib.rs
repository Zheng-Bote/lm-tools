//! Gemeinsamer Kern der lokalen LM-Werkzeuge: Hardware erkennen, ein passendes
//! GGUF-Modell auswählen und damit Text erzeugen.

pub mod catalog;
pub mod chunk;
pub mod contract;
pub mod engine;
pub mod guard;
pub mod hardware;
pub mod language;
pub mod select;
pub mod tasks;
pub mod verify;
