using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;

namespace VohuManah.Application.Library.Authenticator.RevealQr;

public sealed record RevealQrCommand(
    long UserId,
    string? Password) : ICommand<TotpEnrollment>;
