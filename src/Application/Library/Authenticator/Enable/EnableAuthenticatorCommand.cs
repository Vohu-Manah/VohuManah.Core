using VohuManah.Application.Abstractions.Messaging;

namespace VohuManah.Application.Library.Authenticator.Enable;

public sealed record EnableAuthenticatorCommand(long UserId) : ICommand;
