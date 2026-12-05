#!/usr/bin/env node
/**
 * Promote a synced node to a consensus authority.
 *
 * Builds the session-key ownership proof this runtime demands, then submits
 * `session.setKeys` and `staking.joinValidators` from the validator account.
 *
 * `pallet_session::set_keys` verifies, for every key type, a proof of possession:
 *   statement = b"POP_" || SCALE(account_id)
 *   proof     = SCALE((sig_babe_sr25519, sig_grandpa_ed25519))
 *
 * The session mnemonics are read from reef's keystore over SSH into memory only:
 * they are never written to disk, passed as argv, or printed.
 *
 * Usage:
 *   NODE_PATH=<repo>/ui/node_modules node scripts/promote-validator.js \
 *     --rpc ws://100.119.97.38:9944 \
 *     --validator ~/.belizechain-keys/<account>.json \
 *     --ssh-host reef --compute 100 --location "Belize City"
 *
 * `--ssh-host` is the node that holds the session keys; the script reads its
 * keystore over SSH so the key material is never copied to the workstation.
 * Rotation on the node (`author_rotateKeys`) needs `--rpc-methods Unsafe` for
 * one restart; see docs/operations/PROMOTION_LOG_2026-12-05.md.
 */
const fs = require("fs");
const path = require("path");
const { execFileSync } = require("child_process");
const { ApiPromise, WsProvider, Keyring } = require("@polkadot/api");
const { cryptoWaitReady } = require("@polkadot/util-crypto");
const { u8aConcat, u8aToHex } = require("@polkadot/util");

const SS58 = 1981;
const DALLA = 10n ** 12n;
const KEYSTORE = "/data/chain/chains/belizechain_testnet/keystore";

function arg(name, fallback) {
  const i = process.argv.indexOf(`--${name}`);
  return i >= 0 ? process.argv[i + 1] : fallback;
}

function loadMnemonic(file) {
  const raw = fs.readFileSync(file, "utf8").trim();
  let record;
  try {
    record = JSON.parse(raw);
  } catch {
    record = { mnemonic: raw };
  }
  const phrase = record.mnemonic || record.secretPhrase;
  if (!phrase) throw new Error(`${file}: no mnemonic or secretPhrase`);
  return phrase;
}

/** Read a keystore entry's mnemonic from the node over SSH. Returns a string. */
function readKeystore(host, prefix) {
  const out = execFileSync(
    "ssh",
    [host, `sudo find ${KEYSTORE} -name '${prefix}*' -exec cat {} \\;`],
    { encoding: "utf8" },
  ).trim();
  return JSON.parse(out);
}

async function send(api, tx, pair, label) {
  return new Promise((resolve, reject) => {
    let unsub;
    const timer = setTimeout(() => {
      if (unsub) unsub();
      reject(new Error(`${label}: timeout after 120s`));
    }, 120_000);
    tx.signAndSend(pair, ({ status, dispatchError }) => {
      if (dispatchError) {
        clearTimeout(timer);
        let message = dispatchError.toString();
        if (dispatchError.isModule) {
          const e = api.registry.findMetaError(dispatchError.asModule);
          message = `${e.section}.${e.name}: ${e.docs.join(" ")}`;
        }
        if (unsub) unsub();
        reject(new Error(`${label}: ${message}`));
      } else if (status.isFinalized) {
        clearTimeout(timer);
        if (unsub) unsub();
        console.log(`  ok  ${label} @ ${status.asFinalized}`);
        resolve();
      }
    })
      .then((u) => {
        unsub = u;
      })
      .catch((e) => {
        clearTimeout(timer);
        reject(e);
      });
  });
}

(async () => {
  const rpc = arg("rpc", "ws://100.119.97.38:9944");
  const validatorFile = arg(
    "validator",
    path.join(process.env.HOME, ".belizechain-keys", "reef-validator-2026-12-05.json"),
  );
  const sshHost = arg("ssh-host", null);
  const stake = BigInt(arg("stake", (1000n * DALLA).toString()));
  const compute = Number(arg("compute", "100"));
  const location = Array.from(Buffer.from(arg("location", "Belize City"), "utf8"));

  if (!sshHost) throw new Error("--ssh-host is required (the node holding the session keys)");

  await cryptoWaitReady();
  const account = new Keyring({ type: "sr25519", ss58Format: SS58 }).addFromMnemonic(
    loadMnemonic(validatorFile),
  );
  console.log(`validator ${account.address}`);

  const babe = new Keyring({ type: "sr25519", ss58Format: SS58 }).addFromMnemonic(
    readKeystore(sshHost, "62616265"),
  );
  const grandpa = new Keyring({ type: "ed25519", ss58Format: SS58 }).addFromMnemonic(
    readKeystore(sshHost, "6772616e"),
  );
  console.log(`babe      ${u8aToHex(babe.publicKey)}`);
  console.log(`grandpa   ${u8aToHex(grandpa.publicKey)}`);

  // statement = b"POP_" || SCALE(account id); AccountId32 encodes to its 32 raw bytes.
  const statement = u8aConcat(Buffer.from("POP_", "ascii"), account.publicKey);
  const proof = u8aConcat(babe.sign(statement), grandpa.sign(statement));
  console.log(`proof     ${u8aToHex(proof).slice(0, 24)}… (${proof.length} bytes)`);

  const api = await ApiPromise.create({ provider: new WsProvider(rpc), noInitWarn: true });
  try {
    const keys = { babe: u8aToHex(babe.publicKey), grandpa: u8aToHex(grandpa.publicKey) };

    const queued = await api.query.session.nextKeys(account.address);
    const queuedJson = queued.isSome ? queued.unwrap().toJSON() : null;
    if (queuedJson && queuedJson.babe === keys.babe && queuedJson.grandpa === keys.grandpa) {
      console.log("  ok  session keys already queued");
    } else {
      await send(api, api.tx.session.setKeys(keys, u8aToHex(proof)), account, "session.setKeys");
    }

    const existing = await api.query.staking.validators(account.address);
    if (existing.isSome) {
      console.log("  ok  already a staking validator");
    } else {
      await send(
        api,
        api.tx.staking.joinValidators(stake.toString(), compute, location),
        account,
        "staking.joinValidators",
      );
    }

    const sessionNow = (await api.query.session.validators()).map((a) => a.toString());
    console.log(`session.validators : ${sessionNow.join(",")}`);
    console.log("authority set changes at the next epoch boundary (~30 min)");
  } finally {
    await api.disconnect();
  }
})().catch((e) => {
  console.error(`FAIL ${e.message}`);
  process.exit(1);
});
