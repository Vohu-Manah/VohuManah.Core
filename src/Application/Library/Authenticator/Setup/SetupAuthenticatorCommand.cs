using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;

namespace VohuManah.Application.Library.Authenticator.Setup;

public sealed record SetupAuthenticatorCommand(
    long UserId) : ICommand<TotpEnrollment>;
