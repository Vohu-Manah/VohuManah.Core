using VohuManah.Application.Abstractions.Messaging;

namespace VohuManah.Application.Library.Authenticator.RegenerateRecoveryCodes;

public sealed record RegenerateRecoveryCodesCommand(long UserId) : ICommand<RegenerateRecoveryCodesResponse>;
