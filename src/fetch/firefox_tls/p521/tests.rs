//! secp521r1 as a rustls key-exchange group: two parties agree, and a share
//! that is not a point is refused. The handshake against a server that speaks
//! nothing else is in `../handshake_tests.rs`.

use super::*;

#[test]
fn two_exchanges_derive_the_same_secret_from_uncompressed_points() {
    assert_eq!(SECP521R1.name(), NamedGroup::secp521r1);
    let (ours, theirs) = (SECP521R1.start().unwrap(), SECP521R1.start().unwrap());
    assert_eq!(ours.group(), NamedGroup::secp521r1);
    // 0x04, then two 66-byte coordinates.
    let (our_share, their_share) = (ours.pub_key().to_vec(), theirs.pub_key().to_vec());
    assert_eq!((our_share.len(), our_share[0]), (133, 4));
    assert_ne!(our_share, their_share);
    let (a, b) = (
        ours.complete(&their_share).unwrap(),
        theirs.complete(&our_share).unwrap(),
    );
    assert_eq!(a.secret_bytes().len(), 66);
    assert_eq!(a.secret_bytes(), b.secret_bytes());
}

#[test]
fn a_share_that_is_not_a_point_on_the_curve_is_the_peers_fault() {
    let err = SECP521R1
        .start()
        .unwrap()
        .complete(&[4; 133])
        .err()
        .unwrap();
    assert_eq!(err, Error::from(PeerMisbehaved::InvalidKeyShare));
}
