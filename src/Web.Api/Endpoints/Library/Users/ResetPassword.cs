using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Users.ResetPassword;
using VohuManah.Web.Api.Extensions;
using VohuManah.Web.Api.Http;
using VohuManah.SharedKernel;

namespace VohuManah.Web.Api.Endpoints.Library.Users;

internal sealed class ResetPassword : IEndpoint
{
    public sealed record Request(string ResetToken, string NewPassword);

    public void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/users/reset-password", async (
            Request request,
            ICommandHandler<ResetPasswordCommand> handler,
            CancellationToken cancellationToken) =>
        {
            var command = new ResetPasswordCommand(request.ResetToken, request.NewPassword);

            Result result = await handler.Handle(command, cancellationToken);

            return result.Match(() => Results.Ok(true), CustomResults.Problem);
        })
        .AllowAnonymous()
        .WithTags("Library.Users");
    }
}
