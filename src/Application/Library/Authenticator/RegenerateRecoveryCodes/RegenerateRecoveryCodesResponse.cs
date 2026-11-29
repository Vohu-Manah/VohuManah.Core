namespace VohuManah.Application.Library.Authenticator.RegenerateRecoveryCodes;

public sealed record RegenerateRecoveryCodesResponse(IReadOnlyList<string> RecoveryCodes);
