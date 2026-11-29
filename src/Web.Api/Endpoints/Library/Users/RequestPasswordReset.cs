using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Users.ResetPassword;
using VohuManah.Web.Api.Extensions;
using VohuManah.Web.Api.Http;
using VohuManah.SharedKernel;

namespace VohuManah.Web.Api.Endpoints.Library.Users;

internal sealed class RequestPasswordReset : IEndpoint
{
    public sealed record Request(string UserId);

    public void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/users/request-password-reset", async (
            Request request,
            ICommandHandler<RequestPasswordResetCommand, RequestPasswordResetResponse> handler,
            CancellationToken cancellationToken) =>
        {
            var command = new RequestPasswordResetCommand(request.UserId);

            Result<RequestPasswordResetResponse> result = await handler.Handle(command, cancellationToken);

            return result.Match(Results.Ok, CustomResults.Problem);
        })
        .AllowAnonymous()
        .WithTags("Library.Users");
    }
}
