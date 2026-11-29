using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Authenticator.Disable;

internal sealed class DisableAuthenticatorCommandHandler(
    IAuthenticatorService authenticatorService) : ICommandHandler<DisableAuthenticatorCommand>
{
    public Task<Result> Handle(DisableAuthenticatorCommand command, CancellationToken cancellationToken)
        => authenticatorService.DisableAsync(command.UserId, command.Password, cancellationToken);
}
