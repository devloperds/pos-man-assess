import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PositionProgram } from "../target/types/position_program";
import { expect } from "chai";

describe("position_program", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.positionProgram as Program<PositionProgram>;
  const owner = provider.wallet.publicKey;

  let positionKeypair: anchor.web3.Keypair;

  beforeEach(() => {
    positionKeypair = anchor.web3.Keypair.generate();
  });

  it("Initializes a position", async () => {
    const size = new anchor.BN(100);
    const leverage = 10;
    const isLong = true;

    const tx = await program.methods
      .initializePosition(size, leverage, isLong)
      .accounts({
        position: positionKeypair.publicKey,
        owner: owner,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([positionKeypair])
      .rpc();

    console.log("Initialize transaction signature", tx);

    const positionAccount = await program.account.position.fetch(
      positionKeypair.publicKey
    );

    expect(positionAccount.owner.toString()).to.equal(owner.toString());
    expect(positionAccount.size.toNumber()).to.equal(100);
    expect(positionAccount.leverage).to.equal(10);
    expect(positionAccount.isLong).to.equal(true);
  });

  it("Updates a position", async () => {
    // First initialize
    await program.methods
      .initializePosition(new anchor.BN(100), 10, true)
      .accounts({
        position: positionKeypair.publicKey,
        owner: owner,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([positionKeypair])
      .rpc();

    // Then update
    const additionalSize = new anchor.BN(50);
    const currentPrice = new anchor.BN(50000);

    await program.methods
      .updatePosition(additionalSize, currentPrice)
      .accounts({
        position: positionKeypair.publicKey,
        owner: owner,
      })
      .rpc();

    const positionAccount = await program.account.position.fetch(
      positionKeypair.publicKey
    );

    expect(positionAccount.size.toNumber()).to.equal(150);
  });

  it("Closes a position", async () => {
    // Initialize position
    await program.methods
      .initializePosition(new anchor.BN(100), 10, true)
      .accounts({
        position: positionKeypair.publicKey,
        owner: owner,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([positionKeypair])
      .rpc();

    // Close position
    const exitPrice = new anchor.BN(51000);

    await program.methods
      .closePosition(exitPrice)
      .accounts({
        position: positionKeypair.publicKey,
        owner: owner,
      })
      .rpc();

    const positionAccount = await program.account.position.fetch(
      positionKeypair.publicKey
    );

    expect(positionAccount.size.toNumber()).to.equal(0);
  });
});
