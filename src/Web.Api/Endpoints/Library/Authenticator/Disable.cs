using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Authenticator.Disable;
using VohuManah.SharedKernel;
using System.Security.Claims;
using VohuManah.Web.Api.Endpoints.Attributes;
using VohuManah.Web.Api.Http;

namespace VohuManah.Web.Api.Endpoints.Library.Authenticator;

internal sealed class Disable : BaseEndpoint
{
    public sealed record Request(string? Password);

    public override void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/auth/authenticator/disable", async (
            Request request,
            ClaimsPrincipal user,
            ICommandHandler<DisableAuthenticatorCommand> handler,
            CancellationToken cancellationToken) =>
        {
            var userIdClaim = user.FindFirst(ClaimTypes.NameIdentifier)?.Value;
            if (string.IsNullOrEmpty(userIdClaim) || !long.TryParse(userIdClaim, out var userId))
            {
                return CustomResults.Problem(
                    title: "خطا در احراز هویت",
                    detail: "شناسه کاربر یافت نشد");
            }

            var command = new DisableAuthenticatorCommand(userId, request.Password);

            Result result = await handler.Handle(command, cancellationToken);

            return result.IsSuccess ? Results.NoContent() : CustomResults.Problem(result);
        })
        .ApplyRoleAuthorization(this)
        .WithTags("Library.Authenticator");
    }
}
