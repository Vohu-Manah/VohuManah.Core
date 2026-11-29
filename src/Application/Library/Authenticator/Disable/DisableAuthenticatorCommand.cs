using VohuManah.Application.Abstractions.Messaging;

namespace VohuManah.Application.Library.Authenticator.Disable;

public sealed record DisableAuthenticatorCommand(
    long UserId,
    string? Password) : ICommand;
