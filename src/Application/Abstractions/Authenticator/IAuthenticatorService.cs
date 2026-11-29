using VohuManah.SharedKernel;

namespace VohuManah.Application.Abstractions.Authenticator;

public interface IAuthenticatorService
{
    Task<Result<TotpEnrollment>> SetupAsync(long userId, CancellationToken ct);
    Task<Result> EnableAsync(long userId, CancellationToken ct);
    Task<Result<TotpEnrollment>> RevealAsync(long userId, string? password, CancellationToken ct);
    Task<Result<AuthenticatorConfirmResult>> ConfirmAsync(long userId, string code, CancellationToken ct);
    Task<Result> DisableAsync(long userId, string? password, CancellationToken ct);
    Task<Result> VerifyCodeAsync(long userId, string code, CancellationToken ct);
}

public sealed record AuthenticatorConfirmResult(IReadOnlyList<string>? RecoveryCodes);
