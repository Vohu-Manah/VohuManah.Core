using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Authenticator.Enable;

internal sealed class EnableAuthenticatorCommandHandler(
    IAuthenticatorService authenticatorService) : ICommandHandler<EnableAuthenticatorCommand>
{
    public Task<Result> Handle(EnableAuthenticatorCommand command, CancellationToken cancellationToken)
        => authenticatorService.EnableAsync(command.UserId, cancellationToken);
}
