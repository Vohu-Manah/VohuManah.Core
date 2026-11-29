using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;

namespace VohuManah.Application.Library.Authenticator.Confirm;

public sealed record ConfirmAuthenticatorCommand(
    long UserId,
    string Code) : ICommand<AuthenticatorConfirmResult>;
