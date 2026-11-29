using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Authenticator.Setup;

internal sealed class SetupAuthenticatorCommandHandler(
    IAuthenticatorService authenticatorService) : ICommandHandler<SetupAuthenticatorCommand, TotpEnrollment>
{
    public Task<Result<TotpEnrollment>> Handle(SetupAuthenticatorCommand command, CancellationToken cancellationToken)
        => authenticatorService.SetupAsync(command.UserId, cancellationToken);
}
