using System.Security.Claims;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Authenticator.RegenerateRecoveryCodes;
using VohuManah.Web.Api.Extensions;
using VohuManah.Web.Api.Http;
using VohuManah.SharedKernel;

namespace VohuManah.Web.Api.Endpoints.Library.Users;

internal sealed class RegenerateRecoveryCodes : IEndpoint
{
    public void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/auth/authenticator/regenerate-recovery-codes", async (
            HttpContext httpContext,
            ICommandHandler<RegenerateRecoveryCodesCommand, RegenerateRecoveryCodesResponse> handler,
            CancellationToken cancellationToken) =>
        {
            string? userIdClaim = httpContext.User.FindFirst(ClaimTypes.NameIdentifier)?.Value;

            if (userIdClaim == null || !long.TryParse(userIdClaim, out long userId))
            {
                return CustomResults.Problem(title: "خطا", detail: "کاربر یافت نشد");
            }

            var command = new RegenerateRecoveryCodesCommand(userId);

            Result<RegenerateRecoveryCodesResponse> result = await handler.Handle(command, cancellationToken);

            return result.Match(Results.Ok, CustomResults.Problem);
        })
        .RequireAuthorization()
        .WithTags("Library.Users");
    }
}
