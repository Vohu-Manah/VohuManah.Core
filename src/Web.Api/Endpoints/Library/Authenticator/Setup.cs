using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Authenticator.Setup;
using VohuManah.SharedKernel;
using System.Security.Claims;
using VohuManah.Web.Api.Endpoints.Attributes;
using VohuManah.Web.Api.Http;

namespace VohuManah.Web.Api.Endpoints.Library.Authenticator;

internal sealed class Setup : BaseEndpoint
{
    public override void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/auth/authenticator/setup", async (
            ClaimsPrincipal user,
            ICommandHandler<SetupAuthenticatorCommand, TotpEnrollment> handler,
            CancellationToken cancellationToken) =>
        {
            var userIdClaim = user.FindFirst(ClaimTypes.NameIdentifier)?.Value;
            if (string.IsNullOrEmpty(userIdClaim) || !long.TryParse(userIdClaim, out var userId))
            {
                return CustomResults.Problem(
                    title: "خطا در احراز هویت",
                    detail: "شناسه کاربر یافت نشد");
            }

            var command = new SetupAuthenticatorCommand(userId);

            Result<TotpEnrollment> result = await handler.Handle(command, cancellationToken);

            return result.IsSuccess
                ? Results.Ok(result.Value)
                : CustomResults.Problem(title: result.Error.Code, detail: result.Error.Description);
        })
        .ApplyRoleAuthorization(this)
        .WithTags("Library.Authenticator");
    }
}
