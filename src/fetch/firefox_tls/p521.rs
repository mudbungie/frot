//! secp521r1 (IANA group 25) for the persona's group list (`bl-beec`,
//! identity.md §16.2). Firefox offers it; rustls's aws-lc-rs provider ships
//! X25519MLKEM768, x25519, P-256 and P-384 only, though aws-lc itself has
//! P-521. This is that one group as a rustls [`SupportedKxGroup`], so a server
//! that picks it is answered rather than refused. Both TLS versions use the
//! same share: an uncompressed point out, the x-coordinate as the secret.

use aws_lc_rs::agreement::{
    agree_ephemeral, EphemeralPrivateKey, PublicKey, UnparsedPublicKey, ECDH_P521,
};
use aws_lc_rs::rand::SystemRandom;
use rustls::crypto::{ActiveKeyExchange, SharedSecret, SupportedKxGroup};
use rustls::{Error, NamedGroup, PeerMisbehaved};

/// secp521r1 over `aws_lc_rs::agreement::ECDH_P521`.
pub(super) static SECP521R1: &dyn SupportedKxGroup = &Secp521r1;

#[derive(Debug)]
struct Secp521r1;

impl SupportedKxGroup for Secp521r1 {
    fn start(&self) -> Result<Box<dyn ActiveKeyExchange>, Error> {
        // aws-lc fails here only if its own random source does, which rustls
        // would already have reported while building the ClientHello.
        let private = EphemeralPrivateKey::generate(&ECDH_P521, &SystemRandom::new())
            .expect("aws-lc generates a P-521 key");
        let public = private
            .compute_public_key()
            .expect("a generated key has a public key");
        Ok(Box::new(Exchange { private, public }))
    }

    fn name(&self) -> NamedGroup {
        NamedGroup::secp521r1
    }
}

struct Exchange {
    private: EphemeralPrivateKey,
    public: PublicKey,
}

impl ActiveKeyExchange for Exchange {
    /// A peer share that is not a point on the curve is the peer's fault.
    fn complete(self: Box<Self>, peer: &[u8]) -> Result<SharedSecret, Error> {
        agree_ephemeral(
            self.private,
            UnparsedPublicKey::new(&ECDH_P521, peer),
            Error::from(PeerMisbehaved::InvalidKeyShare),
            |secret| Ok(SharedSecret::from(secret)),
        )
    }

    fn pub_key(&self) -> &[u8] {
        self.public.as_ref()
    }

    fn group(&self) -> NamedGroup {
        NamedGroup::secp521r1
    }
}

#[cfg(test)]
mod tests;
