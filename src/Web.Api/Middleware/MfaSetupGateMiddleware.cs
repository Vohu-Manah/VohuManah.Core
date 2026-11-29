using VohuManah.Application.Abstractions.Authentication;
using Microsoft.AspNetCore.Http;

namespace VohuManah.Web.Api.Middleware;

public sealed class MfaSetupGateMiddleware
{
    private readonly RequestDelegate _next;
    private static readonly string[] BypassPrefixes =
    {
        "/library/auth/authenticator",
        "/library/users/login",
        "/library/users/refresh-token",
        "/library/users/logout",
        "/library/users/logout-all",
        "/library/users/revoke-token",
        "/library/users/profile",
        "/library/users/change-password",
        "/library/human-verify"
    };

    public MfaSetupGateMiddleware(RequestDelegate next)
    {
        _next = next;
    }

    public async Task InvokeAsync(HttpContext context)
    {
        if (context.User.Identity?.IsAuthenticated == true &&
            context.User.HasClaim(c => c.Type == AuthenticatorClaimTypes.SetupRequired))
        {
            string path = context.Request.Path.Value ?? string.Empty;
            bool bypass = BypassPrefixes.Any(p => path.StartsWith(p, StringComparison.OrdinalIgnoreCase));

            if (!bypass)
            {
                context.Response.StatusCode = StatusCodes.Status403Forbidden;
                await context.Response.WriteAsJsonAsync(new
                {
                    status = 403,
                    title = "Setup لازم است",
                    detail = "برای ادامه باید تایید دو مرحله\u200Cای را تنظیم کنید",
                    code = "AUTHENTICATOR_SETUP_REQUIRED"
                });
                return;
            }
        }

        await _next(context);
    }
}
