import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Vault } from "../target/types/vault";

describe("vault", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.blueshiftAnchorVault as Program<BlueshiftAnchorVault>;

  const user = anchor.web3.Keypair.generate();
  const vault = anchor.web3.Keypair.generate();

  before(async () => {
    // Airdrop SOL to user to pay for account creation
    const connection = anchor.getProvider().connection;
    const airdropSig = await connection.requestAirdrop(user.publicKey, 10 * anchor.web3.LAMPORTS_PER_SOL);
    await connection.confirmTransaction(airdropSig);
  });

  it("Deposit!", async () => {
    // Add your test here.
    const tx = await program.methods.deposit(new anchor.BN(10000000)).accounts({
      signer: user.publicKey,
      // vault: vault.publicKey,
    }).signers([user]).rpc();
    console.log("Your transaction signature", tx);
  });
});
