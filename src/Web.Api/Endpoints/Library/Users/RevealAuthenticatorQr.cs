using System.Security.Claims;
using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Application.Library.Authenticator.RevealQr;
using VohuManah.Web.Api.Extensions;
using VohuManah.Web.Api.Http;
using VohuManah.SharedKernel;

namespace VohuManah.Web.Api.Endpoints.Library.Users;

internal sealed class RevealAuthenticatorQr : BaseEndpoint
{
    public sealed record Request(string? Password);

    public override void MapEndpoint(IEndpointRouteBuilder app)
    {
        app.MapPost("library/auth/authenticator/reveal-qr", async (
            Request request,
            ClaimsPrincipal user,
            ICommandHandler<RevealQrCommand, TotpEnrollment> handler,
            CancellationToken cancellationToken) =>
        {
            string? userIdClaim = user.FindFirst(ClaimTypes.NameIdentifier)?.Value;

            if (userIdClaim == null || !long.TryParse(userIdClaim, out long userId))
            {
                return CustomResults.Problem(title: "خطا", detail: "کاربر یافت نشد");
            }

            var command = new RevealQrCommand(userId, request.Password);

            Result<TotpEnrollment> result = await handler.Handle(command, cancellationToken);

            return result.Match(Results.Ok, CustomResults.Problem);
        })
        .RequireAuthorization()
        .WithTags("Library.Users");
    }
}
