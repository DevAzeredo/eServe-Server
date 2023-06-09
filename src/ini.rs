use openssl::crypto::hash::Type;
use openssl::crypto::pkcs12::Pkcs12;
use openssl::crypto::pkey::PKey;
use openssl::crypto::rsa::Rsa;
use openssl::crypto::x509::X509;
use openssl::error::ErrorStack;
use reqwest::{Client, Result};
use std::collections::HashMap;
use std::io::Write;
use std::process::Command;

fn generate_random_id() -> String {
    let choices: Vec<char> = (0..=9).chain(('a'..='z')).collect();
    let mut rng = rand::thread_rng();
    let device_id: String = (0..12)
        .map(|_| choices[rng.gen_range(0..choices.len())])
        .collect();
    device_id
}

fn save_cert(cert: &Pkcs12, name: &str) -> Result<()> {
    let path = format!("{}/{}", std::env::current_dir()?.to_string_lossy(), name); // caminho do certificado
    let mut cert_file = std::fs::File::create(&path)?;
    cert_file.write_all(&cert.export())?;
    Ok(())
}

fn main() {
    init();

    log("Starting PyNubank context creation.", &Fore::MAGENTA.to_string());

    let device_id = generate_random_id();

    let cpf = input("[>] Enter your CPF(Numbers only): ").unwrap();
    let password = input("[>] Enter your CPF(Numbers only): ").unwrap();// Enter your password (Used on the app/website

    let generator = CertificateGenerator::new(cpf, password, device_id); // construtor do Certificado

    log("Requesting e-mail code", &Fore::BLUE.to_string());
    let email = match generator.request_code() {
        Ok(email) => email,
        Err(_) => {
            log("Failed to request code. Check your credentials!", &Fore::RED.to_string());
            return;
        }
    };

    log(&format!("Email sent to {}", email), &Fore::BLUE.to_string());
    let code = input("[>] Type the code received by email: ").unwrap();

    let (cert1, cert2) = match generator.exchange_certs(&code) {
        Ok((cert1, cert2)) => (cert1, cert2),
        Err(_) => {
            log("Failed to exchange certificates.", &Fore::RED.to_string());
            return;
        }
    };

    save_cert(&cert1, "cert.p12").unwrap();

    println!("{}Certificates generated successfully. (cert.p12)", &Fore::GREEN.to_string());
    println!("{}Warning, keep these certificates safe (Do not share or version in git)", &Fore::YELLOW.to_string());
}

