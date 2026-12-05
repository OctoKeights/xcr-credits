// ============================================================================================== //
//                          ..::-----::..                                                         //
//                    ..::--=============--::..                     CREDITS (XCR)                 //
//              ..::--=========================--::..               ----------------------------- //
//        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  //
//  ..::--==================-------------==================--::..                                 //
// :==================-------------------------==================:  INTEGRITY                     //
// :==============---------------------------------==============:  INNOVATION                    //
// :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           //
// :=========--------###---------------------###--------=========:                                //
// :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      //
// :=========--------#####-----------------#####--------=========:  Apache-2.0                    //
// :=================#####=================#####=================:  Copyright (c) 2026 Credits    //
// :---------======###############################======---------:                                //
// :---------======###############################======---------:  ----------------------------- //
// :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci //
// :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy //
//  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe //
//  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs //
//  :----------=============######+######=============----------:   xgdo xgfu                     //
//   :----------=============###########=============----------:    ----------------------------- //
//    :----------=============#########=============----------:                                   //
//     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  //
//      :-----------============#####============-----------:                                     //
//        :-----------===========###===========-----------:                                       //
//         :------------==========#==========------------:                                        //
//           :-------------===============-------------:                                          //
//             ::---------------=====---------------::                                            //
//                ::-------------------------------::                                             //
//                   ::-------------------------::                                                //
//                       :::---------------:::                                                    //
//                            :::::::::::                                                         //
// ============================================================================================== //

//! The node's own identity key and its node wallet: created on first run, loaded afterwards.

use super::*;
use xcr_secrets::key_file::{NODE_IDENTITY, PLAIN_WALLET, SEALED_WALLET};

pub(super) const NODE_KEY_MAGIC: [u8; 8] = *b"XCRNKEY1";
pub(super) const WALLET_FILE_MAGIC: [u8; 8] = *b"XCRSEED1";

/// Loads this node's peer and validator identity, or makes one.
///
/// An identity made by an earlier build is guessable (`docs/QUANTUM_READINESS.md` §3.4): anyone
/// could sign votes as this validator. It holds no money and committees are elected afresh each
/// epoch, so it is replaced automatically; the old file is kept beside it for reference.
///
/// The magic is the format's version ([`xcr_secrets::key_file::NODE_IDENTITY`]). A file a newer
/// version wrote is refused and left as it is (the node does not start); a file that is not an
/// identity at all is moved aside to `node_identity.unreadable.bin`, never overwritten. The key
/// is written so only this user can read it ([`xcr_secrets::write_owner_only_file`]). A key an
/// older build left readable by others is rewritten the same way the next time it loads.
pub(super) fn load_or_create_node_identity(data_dir: &Path) -> io::Result<PeerIdentity> {
    let key_path = data_dir.join("node_identity.bin");
    if key_path.exists() {
        let raw = fs::read(&key_path)?;
        NODE_IDENTITY.refuse_newer(&key_path, &raw)?;
        if raw.len() != 40 || raw[..8] != NODE_KEY_MAGIC {
            let aside = data_dir.join("node_identity.unreadable.bin");
            xcr_durable_fs::rename_durably(&key_path, &aside)?;
            println!(
                "{} could not be read, so this node has a new identity. The old file is in {}.",
                key_path.display(),
                aside.display()
            );
        } else {
            let mut seed = [0u8; 32];
            seed.copy_from_slice(&raw[8..40]);
            if xcr_secrets::is_current_seed(&seed) {
                // An identity from before this write was a normal file (readable by every
                // user on the machine). Replace it with the same bytes, owner-only. One that
                // is already private is left where it is.
                if !xcr_secrets::is_owner_only(&key_path) {
                    xcr_secrets::write_owner_only_file(&key_path, &raw)?;
                }
                return Ok(PeerIdentity::from_seed(seed));
            }
            let old = data_dir.join("node_identity.earlier-build.bin");
            fs::rename(&key_path, &old)?;
            println!(
                "Replaced this node's identity: it was made by an earlier build and could be guessed. The old key is in {}.",
                old.display()
            );
        }
    }
    let seed = xcr_secrets::new_master_seed();
    let mut out = Vec::with_capacity(40);
    out.extend_from_slice(&NODE_KEY_MAGIC);
    out.extend_from_slice(&seed);
    // Owner-only from the moment the file exists, and the folder is synced, so the move of
    // an old key aside above is durable too: a power cut never leaves the node without a
    // key file it already announced, and never leaves the seed readable by another user.
    xcr_secrets::write_owner_only_file(&key_path, &out)?;
    Ok(PeerIdentity::from_seed(seed))
}

/// The node's own wallet file. An earlier build called it `miner.wallet`.
pub(super) const NODE_WALLET_FILE: &str = "node.wallet";
const EARLIER_NODE_WALLET_FILE: &str = "miner.wallet";

/// Loads or creates `<data_dir>/node.wallet` in standard `XCRSEED1` format so the node can
/// spend the epoch rewards it earned before a person's wallet was named.
///
/// A file left as `miner.wallet` is renamed to `node.wallet` when that name is free. The seed
/// is the same, so the coins stay. A node wallet made by an earlier build is guessable. It may
/// hold rewards, so it is never replaced silently: on mainnet the node refuses to earn into it,
/// and elsewhere it warns. One a newer version wrote is refused with an upgrade message and left
/// as it is. A new one is written owner-only and atomically
/// ([`xcr_secrets::write_owner_only_file`]).
pub(super) fn load_or_create_node_wallet_pubkey(
    data_dir: &Path,
    network: NetworkProfile,
) -> io::Result<PublicKey> {
    let current = data_dir.join(NODE_WALLET_FILE);
    let earlier = data_dir.join(EARLIER_NODE_WALLET_FILE);
    let wallet_path = if !current.exists() && earlier.exists() {
        match fs::rename(&earlier, &current) {
            Ok(()) => current,
            Err(_) => earlier,
        }
    } else {
        current
    };
    let master = if wallet_path.exists() {
        let raw = fs::read(&wallet_path)?;
        PLAIN_WALLET.refuse_newer(&wallet_path, &raw)?;
        SEALED_WALLET.refuse_newer(&wallet_path, &raw)?;
        if raw.len() == 40 && raw[..8] == WALLET_FILE_MAGIC {
            let mut seed = [0u8; 32];
            seed.copy_from_slice(&raw[8..40]);
            if !xcr_secrets::is_current_seed(&seed) {
                let fix = format!(
                    "{} was made by an earlier build and its key can be guessed. Move its money with `xcr-cli move-wallet --wallet {} --new-wallet <new file>`, then delete it so the node makes a new one",
                    wallet_path.display(),
                    wallet_path.display()
                );
                if network == NetworkProfile::Mainnet {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, fix));
                }
                println!("Warning: {fix}.");
            }
            seed
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "corrupted node.wallet header",
            ));
        }
    } else {
        let seed = xcr_secrets::new_master_seed();
        let mut buf = Vec::with_capacity(40);
        buf.extend_from_slice(&WALLET_FILE_MAGIC);
        buf.extend_from_slice(&seed);
        xcr_secrets::write_owner_only_file(&wallet_path, &buf)?;
        seed
    };
    // The key for this network ([`xcr_secrets::network_seed`]): `xcr-cli --testnet` (or `--devnet`)
    // spends from the same file with the same key.
    let pocket_seed =
        xcr_contracts::keys::pocket_secret(&xcr_secrets::network_seed(&master, network));
    Ok(Keypair::from_seed(xcr_contracts::keys::ACCOUNT_SCHEME, pocket_seed).public_key())
}

/// File in the node data folder that names the wallet new rewards should reach.
///
/// It holds a public key only. The wallet seed and the PIN never go in it. The node reads it
/// when it starts, after someone has chosen that wallet. Until then rewards go to `node.wallet`.
/// Coins already earned stay where they were paid.
pub const PAY_TO_FILE: &str = "pay_to.pub";

/// 1 scheme byte and 32 merkle-root bytes.
pub fn pay_to_bytes(pk: &PublicKey) -> [u8; 33] {
    let mut out = [0u8; 33];
    out[0] = pk.scheme as u8;
    out[1..].copy_from_slice(pk.merkle_root.as_bytes());
    out
}

/// The public key in a [`PAY_TO_FILE`], or `None` when the bytes are not that format.
pub fn pay_to_pubkey(bytes: &[u8]) -> Option<PublicKey> {
    if bytes.len() != 33 {
        return None;
    }
    let scheme = SignatureScheme::from_u8(bytes[0])?;
    let mut root = [0u8; 32];
    root.copy_from_slice(&bytes[1..]);
    Some(PublicKey {
        scheme,
        merkle_root: Hash32(root),
    })
}

#[cfg(test)]
mod pay_to_tests {
    use super::*;

    #[test]
    fn a_pay_to_file_roundtrips_and_a_damaged_one_is_refused() {
        let pk = Keypair::from_seed(xcr_contracts::keys::ACCOUNT_SCHEME, [0x41; 32]).public_key();
        let bytes = pay_to_bytes(&pk);
        assert_eq!(pay_to_pubkey(&bytes), Some(pk));
        assert_eq!(bytes.len(), 33);
        assert!(pay_to_pubkey(&[]).is_none());
        assert!(pay_to_pubkey(&[0u8; 33]).is_none());
        assert!(pay_to_pubkey(&[0u8; 32]).is_none());
        let mut flipped = bytes;
        flipped[1] ^= 1;
        assert_ne!(pay_to_pubkey(&flipped), Some(pk));
    }
}
