using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Authenticator.Confirm;
using VohuManah.SharedKernel;
using VohuManah.Web.Api.Endpoints.Attributes;
using VohuManah.Web.Api.Http;
using System.Security.Claims;

namespace VohuManah.Web.Api.Endpoints.Library.Authenticator;

internal sealed class Confirm : BaseEndpoint
{
    public sealed record Request(string Code);

    public override void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/auth/authenticator/confirm", async (
            Request request,
            ClaimsPrincipal user,
            ICommandHandler<ConfirmAuthenticatorCommand, AuthenticatorConfirmResult> handler,
            CancellationToken cancellationToken) =>
        {
            var userIdClaim = user.FindFirst(ClaimTypes.NameIdentifier)?.Value;
            if (string.IsNullOrEmpty(userIdClaim) || !long.TryParse(userIdClaim, out var userId))
            {
                return CustomResults.Problem(
                    title: "خطا در احراز هویت",
                    detail: "شناسه کاربر یافت نشد");
            }

            var command = new ConfirmAuthenticatorCommand(userId, request.Code);

            Result<AuthenticatorConfirmResult> result = await handler.Handle(command, cancellationToken);

            return result.IsSuccess
                ? Results.Ok(new { recoveryCodes = result.Value.RecoveryCodes })
                : CustomResults.Problem(result);
        })
        .ApplyRoleAuthorization(this)
        .WithTags("Library.Authenticator");
    }
}
