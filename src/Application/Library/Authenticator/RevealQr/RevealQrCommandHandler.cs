using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Authenticator.RevealQr;

internal sealed class RevealQrCommandHandler(
    IAuthenticatorService authenticatorService) : ICommandHandler<RevealQrCommand, TotpEnrollment>
{
    private readonly IAuthenticatorService _authenticatorService = authenticatorService;

    public Task<Result<TotpEnrollment>> Handle(RevealQrCommand command, CancellationToken cancellationToken)
        => _authenticatorService.RevealAsync(command.UserId, command.Password, cancellationToken);
}
