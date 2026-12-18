// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 ERIS contributors

use clap::Parser;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::process;

use aes::cipher::{BlockModeEncrypt, KeyIvInit, block_padding::NoPadding};
use sha2::{Digest, Sha256};

const INSTALLER: &[u8] =
    include_bytes!("../../target/x86_64-unknown-linux-musl/release/eris-installer");

const OUTPUT_NAME: &str = "VarUpgrade";
const TRAILER_LEN: usize = 0x4024;
const TRAILER_MAGIC_LEN: usize = 3;
const TRAILER_HASH_OFFSET: usize = 4;
const TRAILER_PAYLOAD_OFFSET: usize = 36;

type Aes128CbcEnc = cbc::Encryptor<aes::Aes128>;

#[derive(Parser)]
#[command(version, about = "Build an ERIS installer")]
struct Arguments {
    /// Your Hyundai TE2 xcryption key as 32 hexadecimal characters
    #[arg(
        short,
        long,
        value_name = "HEX",
        env = "ERIS_KEY",
        hide_env_values = true
    )]
    key: String,

    /// Output path, filename must be VarUpgrade
    #[arg(short, long, value_name = "FILE", default_value = OUTPUT_NAME)]
    output: PathBuf,
}

fn main() {
    if let Err(error) = run(Arguments::parse()) {
        eprintln!("ERIS builder failed: {error}");
        process::exit(1);
    }
}

fn run(arguments: Arguments) -> io::Result<()> {
    if arguments.output.file_name().and_then(|name| name.to_str()) != Some(OUTPUT_NAME) {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("The output filename must be {OUTPUT_NAME}"),
        ));
    }

    if !INSTALLER.starts_with(b"\x7fELF") {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "The embedded installer is not an executable or is corrupt. Rebuild the builder.",
        ));
    }

    println!("Building the ERIS installer...");

    let key = parse_key(&arguments.key)?;
    let container = build_container(INSTALLER, key)?;
    fs::write(&arguments.output, container)?;

    println!("ERIS installer written to {}", arguments.output.display());

    Ok(())
}

fn parse_key(value: &str) -> io::Result<[u8; 16]> {
    let value = value.trim();
    let value = value.strip_prefix("0x").unwrap_or(value);

    let bytes = hex::decode(value)
        .map_err(|_| io::Error::new(ErrorKind::InvalidData, "The key is not valid hexadecimal"))?;

    let key: [u8; 16] = bytes
        .try_into()
        .map_err(|_| io::Error::new(ErrorKind::InvalidData, "The key must be 16 bytes"))?;

    Ok(key)
}

fn build_container(installer: &[u8], key: [u8; 16]) -> io::Result<Vec<u8>> {
    let size = installer.len();
    let size32 = i32::try_from(size).map_err(|_| {
        io::Error::new(
            ErrorKind::InvalidData,
            "The installer is too large for the TER container",
        )
    })?;

    let pad_len = (16 - size % 16) % 16;

    let mut padded = Vec::with_capacity(size + pad_len);
    padded.extend_from_slice(installer);
    padded.resize(size + pad_len, 0);

    let iv = derive_iv(size32);
    let ciphertext =
        Aes128CbcEnc::new(&key.into(), &iv.into()).encrypt_padded_vec::<NoPadding>(&padded);

    let mut trailer = vec![0u8; TRAILER_LEN];
    trailer[..TRAILER_MAGIC_LEN].copy_from_slice(b"TER");
    trailer[TRAILER_PAYLOAD_OFFSET..TRAILER_PAYLOAD_OFFSET + pad_len]
        .copy_from_slice(&ciphertext[size..]);

    let mut hasher = Sha256::new();
    hasher.update(iv);
    hasher.update(&trailer[TRAILER_PAYLOAD_OFFSET..]);
    let hash = hasher.finalize();
    trailer[TRAILER_HASH_OFFSET..TRAILER_PAYLOAD_OFFSET].copy_from_slice(&hash);

    let mut output = Vec::with_capacity(size + TRAILER_LEN);
    output.extend_from_slice(&ciphertext[..size]);
    output.extend_from_slice(&trailer);

    Ok(output)
}

fn derive_iv(size32: i32) -> [u8; 16] {
    let mut hasher = Sha256::new();
    hasher.update(format!("{OUTPUT_NAME}{size32}").as_bytes());

    let digest = hasher.finalize();
    let mut iv = [0u8; 16];
    iv.copy_from_slice(&digest[..16]);
    iv
}
