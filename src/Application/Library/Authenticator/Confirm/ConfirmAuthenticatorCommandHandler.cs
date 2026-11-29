using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Authenticator.Confirm;

internal sealed class ConfirmAuthenticatorCommandHandler(
    IAuthenticatorService authenticatorService) : ICommandHandler<ConfirmAuthenticatorCommand, AuthenticatorConfirmResult>
{
    public Task<Result<AuthenticatorConfirmResult>> Handle(ConfirmAuthenticatorCommand command, CancellationToken cancellationToken)
        => authenticatorService.ConfirmAsync(command.UserId, command.Code, cancellationToken);
}
