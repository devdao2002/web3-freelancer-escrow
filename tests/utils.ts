import * as anchor from "@coral-xyz/anchor";
import {
    createMint,
    getOrCreateAssociatedTokenAccount,
    mintTo,
} from "@solana/spl-token";

export async function createUsdcMint(
    provider: anchor.AnchorProvider,
    authority: anchor.web3.Keypair,
    decimals = 6
) {
    return await createMint(
        provider.connection,
        authority,
        authority.publicKey,
        null,
        decimals
    );
}

export async function createAta(
    provider: anchor.AnchorProvider,
    mint: anchor.web3.PublicKey,
    owner: anchor.web3.PublicKey,
    allowOffCurve = false
) {
    return await getOrCreateAssociatedTokenAccount(
        provider.connection,
        provider.wallet.payer,
        mint,
        owner,
        allowOffCurve
    );
}

export async function mintUsdc(
    provider: anchor.AnchorProvider,
    mint: anchor.web3.PublicKey,
    dest: anchor.web3.PublicKey,
    authority: anchor.web3.Keypair,
    amount: number
) {
    await mintTo(
        provider.connection,
        provider.wallet.payer,
        mint,
        dest,
        authority,
        amount
    );
}