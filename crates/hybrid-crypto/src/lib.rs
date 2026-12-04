//! Hybrid post-quantum + classical cryptography.
//!
//! - KEM: X25519 + ML-KEM-768. Both shared secrets are combined with HKDF-SHA256,
//!   so the result stays safe if either primitive is broken.
//! - Signatures: Ed25519 + ML-DSA-65. A signature is valid only if both verify.
//!
//! Runs natively, inside the Rust Cloudflare Worker, and in the browser via wasm.
//! The RustCrypto PQ crates have not been independently audited.

use ed25519_dalek::{Signer as _, SigningKey as EdSigningKey, Verifier as _, VerifyingKey as EdVerifyingKey};
use hkdf::Hkdf;
use ml_kem::KeyExport as _;
use ml_dsa::{Generate, Keypair, MlDsa65, SigningKey as PqSigningKey};
use ml_kem::{
    MlKem768,
    kem::{Decapsulate, Encapsulate, Kem},
};
use sha2::Sha256;
use x25519_dalek::{PublicKey as XPublic, StaticSecret as XSecret};

const KEM_LABEL: &[u8] = b"gm-hybrid-kem-v1 X25519+ML-KEM-768";

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Random,
    Encoding,
    Verify,
}

fn random32() -> Result<[u8; 32], Error> {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).map_err(|_| Error::Random)?;
    Ok(b)
}

// ---------------------------------------------------------------- KEM

/// Receiver key pair. Keep the secret half private.
pub struct KemKeypair {
    x_sk: XSecret,
    x_pk: XPublic,
    pq_dk: <MlKem768 as Kem>::DecapsulationKey,
    pq_ek: <MlKem768 as Kem>::EncapsulationKey,
}

pub fn kem_generate() -> Result<KemKeypair, Error> {
    let x_sk = XSecret::from(random32()?);
    let x_pk = XPublic::from(&x_sk);
    let (pq_dk, pq_ek) = MlKem768::generate_keypair();
    Ok(KemKeypair { x_sk, x_pk, pq_dk, pq_ek })
}

impl KemKeypair {
    /// Public key bytes: 32 (X25519) then the ML-KEM-768 encapsulation key.
    pub fn public_bytes(&self) -> Vec<u8> {
        let mut out = self.x_pk.as_bytes().to_vec();
        out.extend_from_slice(self.pq_ek.to_bytes().as_ref());
        out
    }

    /// Recover the 32 byte shared key from a ciphertext made by `kem_encapsulate`.
    pub fn decapsulate(&self, ct: &[u8]) -> Result<[u8; 32], Error> {
        if ct.len() < 32 {
            return Err(Error::Encoding);
        }
        let (x_ct, pq_ct) = ct.split_at(32);
        let x_ct: [u8; 32] = x_ct.try_into().map_err(|_| Error::Encoding)?;
        let ss_x = self.x_sk.diffie_hellman(&XPublic::from(x_ct));
        let pq_ct = pq_ct.try_into().map_err(|_| Error::Encoding)?;
        let ss_pq = self.pq_dk.decapsulate(&pq_ct);
        combine(ss_pq.as_ref(), ss_x.as_bytes(), &x_ct, self.x_pk.as_bytes())
    }
}

/// Sender side. Returns `(ciphertext, shared_key)`.
pub fn kem_encapsulate(public: &[u8]) -> Result<(Vec<u8>, [u8; 32]), Error> {
    if public.len() < 32 {
        return Err(Error::Encoding);
    }
    let (x_pk_b, pq_pk_b) = public.split_at(32);
    let x_pk_b: [u8; 32] = x_pk_b.try_into().map_err(|_| Error::Encoding)?;
    let x_pk = XPublic::from(x_pk_b);
    let eph = XSecret::from(random32()?);
    let x_ct = XPublic::from(&eph);
    let ss_x = eph.diffie_hellman(&x_pk);

    let pq_ek = <MlKem768 as Kem>::EncapsulationKey::new(&pq_pk_b.try_into().map_err(|_| Error::Encoding)?)
        .map_err(|_| Error::Encoding)?;
    let (pq_ct, ss_pq) = pq_ek.encapsulate();

    let key = combine(ss_pq.as_ref(), ss_x.as_bytes(), x_ct.as_bytes(), &x_pk_b)?;
    let mut ct = x_ct.as_bytes().to_vec();
    ct.extend_from_slice(pq_ct.as_ref());
    Ok((ct, key))
}

fn combine(ss_pq: &[u8], ss_x: &[u8], x_ct: &[u8], x_pk: &[u8]) -> Result<[u8; 32], Error> {
    let mut ikm = Vec::with_capacity(ss_pq.len() + 96);
    ikm.extend_from_slice(ss_pq);
    ikm.extend_from_slice(ss_x);
    ikm.extend_from_slice(x_ct);
    ikm.extend_from_slice(x_pk);
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(Some(KEM_LABEL), &ikm)
        .expand(b"shared-key", &mut out)
        .map_err(|_| Error::Encoding)?;
    Ok(out)
}

// ---------------------------------------------------------- signatures

pub struct SigKeypair {
    ed: EdSigningKey,
    pq: PqSigningKey<MlDsa65>,
}

pub fn sig_generate() -> Result<SigKeypair, Error> {
    Ok(SigKeypair {
        ed: EdSigningKey::from_bytes(&random32()?),
        pq: PqSigningKey::<MlDsa65>::generate(),
    })
}

impl SigKeypair {
    pub fn verifying_key(&self) -> SigPublic {
        SigPublic { ed: self.ed.verifying_key(), pq: self.pq.verifying_key().clone() }
    }

    /// Signature bytes: 64 (Ed25519) then the ML-DSA-65 signature.
    pub fn sign(&self, msg: &[u8]) -> Vec<u8> {
        let mut out = self.ed.sign(msg).to_bytes().to_vec();
        let pq_sig = self.pq.sign(msg);
        out.extend_from_slice(pq_sig.encode().as_ref());
        out
    }
}

pub struct SigPublic {
    ed: EdVerifyingKey,
    pq: ml_dsa::VerifyingKey<MlDsa65>,
}

impl SigPublic {
    /// Both signatures must be valid.
    pub fn verify(&self, msg: &[u8], sig: &[u8]) -> Result<(), Error> {
        if sig.len() < 64 {
            return Err(Error::Encoding);
        }
        let (ed_b, pq_b) = sig.split_at(64);
        let ed_sig = ed25519_dalek::Signature::from_slice(ed_b).map_err(|_| Error::Encoding)?;
        let pq_sig = ml_dsa::Signature::<MlDsa65>::try_from(pq_b).map_err(|_| Error::Encoding)?;
        let ed_ok = self.ed.verify(msg, &ed_sig).is_ok();
        let pq_ok = self.pq.verify(msg, &pq_sig).is_ok();
        if ed_ok && pq_ok { Ok(()) } else { Err(Error::Verify) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kem_roundtrip() {
        let kp = kem_generate().unwrap();
        let (ct, k1) = kem_encapsulate(&kp.public_bytes()).unwrap();
        assert_eq!(k1, kp.decapsulate(&ct).unwrap());
    }

    #[test]
    fn kem_tamper_changes_key() {
        let kp = kem_generate().unwrap();
        let (mut ct, k1) = kem_encapsulate(&kp.public_bytes()).unwrap();
        ct[0] ^= 1;
        assert_ne!(Ok(k1), kp.decapsulate(&ct));
    }

    #[test]
    fn sign_verify() {
        let kp = sig_generate().unwrap();
        let sig = kp.sign(b"hello");
        let vk = kp.verifying_key();
        assert!(vk.verify(b"hello", &sig).is_ok());
        assert!(vk.verify(b"hellp", &sig).is_err());
        let mut bad = sig.clone();
        let last = bad.len() - 1;
        bad[last] ^= 1;
        assert!(vk.verify(b"hello", &bad).is_err());
    }
}
