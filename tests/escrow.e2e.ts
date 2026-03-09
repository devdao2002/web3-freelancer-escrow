import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Web3FreelancerEscrow } from "../target/types/web3_freelancer_escrow";
import { assert } from "chai";
import { createUsdcMint, createAta, mintUsdc } from "./utils";

describe("web3 freelancer escrow end-to-end", () => {
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const program = anchor.workspace
        .Web3FreelancerEscrow as Program<Web3FreelancerEscrow>;

    const employer = provider.wallet;
    const freelancer = anchor.web3.Keypair.generate();
    const platform = anchor.web3.Keypair.generate();

    let usdcMint: anchor.web3.PublicKey;
    let employerAta: anchor.web3.PublicKey;
    let freelancerAta: anchor.web3.PublicKey;
    let platformAta: anchor.web3.PublicKey;

    const jobId = new anchor.BN(Date.now());
    const milestoneIndex = 0;
    const amount = 1_000_000; // 1 USDC

    let jobPda: anchor.web3.PublicKey;
    let milestonePda: anchor.web3.PublicKey;
    let escrowAta: anchor.web3.PublicKey;
    console.log(anchor.utils.token.TOKEN_PROGRAM_ID.toBase58());

    before(async () => {
        // Airdrop SOL
        await provider.connection.requestAirdrop(
            freelancer.publicKey,
            2 * anchor.web3.LAMPORTS_PER_SOL
        );

        // Create USDC
        usdcMint = await createUsdcMint(
            provider,
            provider.wallet.payer
        );

        employerAta = (
            await createAta(provider, usdcMint, employer.publicKey)
        ).address;

        freelancerAta = (
            await createAta(provider, usdcMint, freelancer.publicKey)
        ).address;

        platformAta = (
            await createAta(provider, usdcMint, platform.publicKey)
        ).address;

        await mintUsdc(
            provider,
            usdcMint,
            employerAta,
            provider.wallet.payer,
            amount
        );

        // Derive Job PDA
        [jobPda] = anchor.web3.PublicKey.findProgramAddressSync(
            [
                Buffer.from("job"),
                employer.publicKey.toBuffer(),
                jobId.toArrayLike(Buffer, "le", 8),
            ],
            program.programId
        );

        // Derive Milestone PDA
        [milestonePda] = anchor.web3.PublicKey.findProgramAddressSync(
            [
                Buffer.from("milestone"),
                jobPda.toBuffer(),
                Buffer.from([milestoneIndex]),
            ],
            program.programId
        );

        escrowAta = (
            await createAta(provider, usdcMint, milestonePda, true)
        ).address;

    });

    it("Create Job", async () => {
        await program.methods
            .createJob(jobId, 1)
            .accounts({
                job: jobPda,
                employer: employer.publicKey,
                freelancer: freelancer.publicKey,
                systemProgram: anchor.web3.SystemProgram.programId,
            })
            .rpc();

        const job = await program.account.job.fetch(jobPda);
        assert.equal(job.totalMilestones, 1);
    });

    it("Fund Milestone", async () => {
        const deadline = Math.floor(Date.now() / 1000) + 3600;

        await program.methods
            .fundMilestone(milestoneIndex, new anchor.BN(amount), new anchor.BN(deadline))
            .accounts({
                job: jobPda,
                milestone: milestonePda,
                employer: employer.publicKey,
                employerAta,
                escrowAta
            })
            .rpc();

        const escrowBal = await provider.connection.getTokenAccountBalance(escrowAta);
        assert.equal(escrowBal.value.amount, amount.toString());
    });

    it("Approve Milestone", async () => {
        await program.methods
            .approveMilestone()
            .accounts({
                milestone: milestonePda,
                job: jobPda,
                employer: employer.publicKey,
                escrowAta,
                platformAta,
                freelancerAta,
            })
            .rpc();

        const freelancerBal = await provider.connection.getTokenAccountBalance(freelancerAta);
        const platformBal = await provider.connection.getTokenAccountBalance(platformAta);

        assert.isAbove(Number(freelancerBal.value.amount), 0);
        assert.isAbove(Number(platformBal.value.amount), 0);
    });
});