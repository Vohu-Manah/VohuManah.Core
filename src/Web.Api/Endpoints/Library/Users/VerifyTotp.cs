using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Users.Login;
using VohuManah.Web.Api.Security;
using VohuManah.SharedKernel;
using VohuManah.Web.Api.Extensions;
using VohuManah.Web.Api.Http;

namespace VohuManah.Web.Api.Endpoints.Library.Users;

internal sealed class VerifyTotp : IEndpoint
{
    public sealed record Request(string ChallengeToken, string Code);

    public void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/users/login/verify-totp", async (
            Request request,
            HttpContext httpContext,
            ICommandHandler<VerifyTotpCommand, LoginLibraryUserResponse> handler,
            CancellationToken cancellationToken) =>
        {
            var command = new VerifyTotpCommand(request.ChallengeToken, request.Code);

            Result<LoginLibraryUserResponse> result = await handler.Handle(command, cancellationToken);

            if (result.IsSuccess && !string.IsNullOrEmpty(result.Value.AccessToken) && !string.IsNullOrEmpty(result.Value.RefreshToken))
            {
                AuthCookies.SetAuthCookies(httpContext, result.Value.AccessToken, result.Value.RefreshToken);
            }

            return result.Match(Results.Ok, CustomResults.Problem);
        })
        .AllowAnonymous()
        .WithTags("Library.Users");
    }
}
