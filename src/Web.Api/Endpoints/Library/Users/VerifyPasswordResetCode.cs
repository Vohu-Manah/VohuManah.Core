using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Users.ResetPassword;
using VohuManah.Web.Api.Extensions;
using VohuManah.Web.Api.Http;
using VohuManah.SharedKernel;

namespace VohuManah.Web.Api.Endpoints.Library.Users;

internal sealed class VerifyPasswordResetCode : IEndpoint
{
    public sealed record Request(string UserId, string Code);

    public void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/users/verify-password-reset-code", async (
            Request request,
            ICommandHandler<VerifyPasswordResetCodeCommand, VerifyPasswordResetCodeResponse> handler,
            CancellationToken cancellationToken) =>
        {
            var command = new VerifyPasswordResetCodeCommand(request.UserId, request.Code);

            Result<VerifyPasswordResetCodeResponse> result = await handler.Handle(command, cancellationToken);

            return result.Match(Results.Ok, CustomResults.Problem);
        })
        .AllowAnonymous()
        .WithTags("Library.Users");
    }
}
