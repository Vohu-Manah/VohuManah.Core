using System;
using System.Threading;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Application.Abstractions.Authentication;
using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using VohuManah.SharedKernel;

namespace VohuManah.Infrastructure.Authenticator;

internal sealed class AuthenticatorService(
    IApplicationDbContext dbContext,
    ITotpService totpService,
    ISecretProtector secretProtector,
    IPasswordHasher passwordHasher,
    IRecoveryCodeService recoveryCodeService) : IAuthenticatorService
{
    private const int MaxFailedAttempts = 5;
    private static readonly TimeSpan LockDuration = TimeSpan.FromMinutes(5);

    public async Task<Result<TotpEnrollment>> SetupAsync(long userId, CancellationToken ct)
    {
        var user = await dbContext.LibraryUsers.FirstOrDefaultAsync(u => u.Id == userId, ct);
        if (user == null) return Result.Failure<TotpEnrollment>(UserErrors.NotFound(userId));

        if (user.IsAuthenticatorEnabled)
            return Result.Failure<TotpEnrollment>(UserAuthenticatorErrors.AlreadyConfigured);

        TotpEnrollment enrollment = totpService.CreateEnrollment(user.UserName);

        var existing = await dbContext.UserAuthenticators.FirstOrDefaultAsync(a => a.UserId == userId, ct);
        if (existing != null)
        {
            existing.EncryptedSecret = secretProtector.Protect(enrollment.Base32Secret);
            existing.IsConfirmed = false;
            existing.CreatedAtUtc = DateTime.UtcNow;
            existing.ConfirmedAtUtc = null;
            existing.FailedAttempts = 0;
            existing.LockedUntilUtc = null;
        }
        else
        {
            dbContext.UserAuthenticators.Add(new UserAuthenticator
            {
                UserId = userId,
                EncryptedSecret = secretProtector.Protect(enrollment.Base32Secret),
                IsConfirmed = false,
                CreatedAtUtc = DateTime.UtcNow
            });
        }

        await dbContext.SaveChangesAsync(ct);
        return Result.Success(enrollment);
    }

    public async Task<Result> EnableAsync(long userId, CancellationToken ct)
    {
        var user = await dbContext.LibraryUsers.FirstOrDefaultAsync(u => u.Id == userId, ct);
        if (user == null) return Result.Failure(UserErrors.NotFound(userId));

        var authenticator = await dbContext.UserAuthenticators.FirstOrDefaultAsync(a => a.UserId == userId, ct);
        if (authenticator == null)
        {
            TotpEnrollment enrollment = totpService.CreateEnrollment(user.UserName);
            dbContext.UserAuthenticators.Add(new UserAuthenticator
            {
                UserId = userId,
                EncryptedSecret = secretProtector.Protect(enrollment.Base32Secret),
                IsConfirmed = true,
                ConfirmedAtUtc = DateTime.UtcNow,
                CreatedAtUtc = DateTime.UtcNow
            });
        }
        else
        {
            authenticator.IsConfirmed = true;
            authenticator.ConfirmedAtUtc = DateTime.UtcNow;
            authenticator.FailedAttempts = 0;
            authenticator.LockedUntilUtc = null;
        }

        user.IsAuthenticatorEnabled = true;
        await dbContext.SaveChangesAsync(ct);
        return Result.Success();
    }

    public async Task<Result<TotpEnrollment>> RevealAsync(long userId, string? password, CancellationToken ct)
    {
        var user = await dbContext.LibraryUsers.FirstOrDefaultAsync(u => u.Id == userId, ct);
        if (user == null) return Result.Failure<TotpEnrollment>(UserErrors.NotFound(userId));

        if (string.IsNullOrWhiteSpace(password) || !passwordHasher.Verify(password, user.Password))
            return Result.Failure<TotpEnrollment>(UserErrors.InvalidCredentials);


        var authenticator = await dbContext.UserAuthenticators.FirstOrDefaultAsync(a => a.UserId == userId, ct);
        if (authenticator == null) return Result.Failure<TotpEnrollment>(UserAuthenticatorErrors.NotConfigured);

        string secret = secretProtector.Unprotect(authenticator.EncryptedSecret);
        string safeIssuer = Uri.EscapeDataString("VohuManah");
        string safeAccount = Uri.EscapeDataString(user.UserName);
        string uri = $"otpauth://totp/{safeIssuer}:{safeAccount}?secret={secret}&issuer={safeIssuer}&algorithm=SHA1&digits=6&period=30";
        return Result.Success(new TotpEnrollment(secret, uri, secret, "VohuManah", user.UserName));
    }

    public async Task<Result<AuthenticatorConfirmResult>> ConfirmAsync(long userId, string code, CancellationToken ct)
    {
        var authenticator = await dbContext.UserAuthenticators.FirstOrDefaultAsync(a => a.UserId == userId, ct);
        if (authenticator == null) return Result.Failure<AuthenticatorConfirmResult>(UserAuthenticatorErrors.NotConfigured);

        var user = await dbContext.LibraryUsers.FirstOrDefaultAsync(u => u.Id == userId, ct);
        if (user == null) return Result.Failure<AuthenticatorConfirmResult>(UserErrors.NotFound(userId));

        if (authenticator.LockedUntilUtc.HasValue && authenticator.LockedUntilUtc.Value > DateTime.UtcNow)
            return Result.Failure<AuthenticatorConfirmResult>(UserAuthenticatorErrors.Locked);

        string secret = secretProtector.Unprotect(authenticator.EncryptedSecret);
        if (!totpService.TryVerify(secret, code, authenticator.LastUsedTimeStep, out long matchedTimeStep))
        {
            authenticator.FailedAttempts++;
            if (authenticator.FailedAttempts >= MaxFailedAttempts)
                authenticator.LockedUntilUtc = DateTime.UtcNow.Add(LockDuration);
            await dbContext.SaveChangesAsync(ct);
            return Result.Failure<AuthenticatorConfirmResult>(UserAuthenticatorErrors.InvalidCode);
        }

        authenticator.IsConfirmed = true;
        authenticator.ConfirmedAtUtc = DateTime.UtcNow;
        authenticator.FailedAttempts = 0;
        authenticator.LockedUntilUtc = null;
        authenticator.LastUsedTimeStep = matchedTimeStep;

        user.IsAuthenticatorEnabled = true;

        IReadOnlyList<string> recoveryCodes = recoveryCodeService.GenerateCodes();
        var hashCodes = recoveryCodes.Select(c => new RecoveryCode
        {
            UserId = userId,
            CodeHash = recoveryCodeService.HashCode(c),
            CreatedAtUtc = DateTime.UtcNow
        }).ToList();
        dbContext.RecoveryCodes.AddRange(hashCodes);

        await dbContext.SaveChangesAsync(ct);
        return Result.Success(new AuthenticatorConfirmResult(recoveryCodes));
    }

    public async Task<Result> VerifyCodeAsync(long userId, string code, CancellationToken ct)
    {
        var authenticator = await dbContext.UserAuthenticators.FirstOrDefaultAsync(a => a.UserId == userId, ct);
        if (authenticator == null) return Result.Failure(UserAuthenticatorErrors.NotConfigured);

        if (!authenticator.IsConfirmed) return Result.Failure(UserAuthenticatorErrors.NotConfigured);

        if (authenticator.LockedUntilUtc.HasValue && authenticator.LockedUntilUtc.Value > DateTime.UtcNow)
            return Result.Failure(UserAuthenticatorErrors.Locked);

        string secret = secretProtector.Unprotect(authenticator.EncryptedSecret);
        if (!totpService.TryVerify(secret, code, authenticator.LastUsedTimeStep, out long matchedTimeStep))
        {
            var recoveries = await dbContext.RecoveryCodes
                .Where(r => r.UserId == userId && r.UsedAtUtc == null)
                .ToListAsync(ct);

            var recovery = recoveries.FirstOrDefault(r => recoveryCodeService.VerifyCode(r.CodeHash, code));
            if (recovery == null)
            {
                authenticator.FailedAttempts++;
                if (authenticator.FailedAttempts >= MaxFailedAttempts)
                    authenticator.LockedUntilUtc = DateTime.UtcNow.Add(LockDuration);
                await dbContext.SaveChangesAsync(ct);
                return Result.Failure(UserAuthenticatorErrors.InvalidCode);
            }

            recovery.UsedAtUtc = DateTime.UtcNow;
            authenticator.FailedAttempts = 0;
            authenticator.LockedUntilUtc = null;
            await dbContext.SaveChangesAsync(ct);
            return Result.Success();
        }

        authenticator.FailedAttempts = 0;
        authenticator.LockedUntilUtc = null;
        authenticator.LastUsedTimeStep = matchedTimeStep;
        await dbContext.SaveChangesAsync(ct);
        return Result.Success();
    }

    public async Task<Result> DisableAsync(long userId, string? password, CancellationToken ct)
    {
        var user = await dbContext.LibraryUsers.FirstOrDefaultAsync(u => u.Id == userId, ct);
        if (user == null) return Result.Failure(UserErrors.NotFound(userId));

        if (!string.IsNullOrWhiteSpace(password) && !passwordHasher.Verify(password, user.Password))
            return Result.Failure(UserErrors.InvalidCredentials);

        var authenticator = await dbContext.UserAuthenticators.FirstOrDefaultAsync(a => a.UserId == userId, ct);
        if (authenticator == null) return Result.Failure(UserAuthenticatorErrors.NotConfigured);

        user.IsAuthenticatorEnabled = false;

        await dbContext.SaveChangesAsync(ct);
        return Result.Success();
    }
}
