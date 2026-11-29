using VohuManah.Application.Abstractions.Authentication;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using Microsoft.Extensions.Configuration;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Users.Tokens;

internal sealed class RefreshAccessTokenCommandHandler(
    IApplicationDbContext dbContext,
    ILibraryTokenProvider tokenProvider,
    IConfiguration configuration) : ICommandHandler<RefreshAccessTokenCommand, RefreshAccessTokenResponse>
{
    public async Task<Result<RefreshAccessTokenResponse>> Handle(RefreshAccessTokenCommand command, CancellationToken cancellationToken)
    {
        RefreshToken? refresh = await dbContext.RefreshTokens
            .SingleOrDefaultAsync(r => r.Token == command.RefreshToken, cancellationToken);

        if (refresh == null || !refresh.IsActive)
        {
            return Result.Failure<RefreshAccessTokenResponse>(Error.Conflict("Auth.InvalidRefresh", "توکن رفرش نامعتبر یا منقضی شده است"));
        }

        User? user = await dbContext.LibraryUsers
            .SingleOrDefaultAsync(u => u.UserName == refresh.UserName, cancellationToken);

        if (user == null)
        {
            return Result.Failure<RefreshAccessTokenResponse>(Error.NotFound("Users.NotFound", "کاربر یافت نشد"));
        }

        refresh.RevokedAtUtc = DateTime.UtcNow;

        string accessToken = await tokenProvider.CreateAsync(user, cancellationToken);

        int refreshDays = configuration.GetValue<int>("Jwt:RefreshTokenDays", 7);

        RefreshToken newRefresh = new RefreshToken
        {
            UserName = user.UserName,
            Token = Guid.NewGuid().ToString("N"),
            ExpiresAtUtc = DateTime.UtcNow.AddDays(refreshDays)
        };

        dbContext.RefreshTokens.Add(newRefresh);
        await dbContext.SaveChangesAsync(cancellationToken);

        bool enforce = configuration.GetValue<bool>("Authenticator:Enforce", true);

        bool hasConfiguredAuthenticator = await dbContext.UserAuthenticators
            .AnyAsync(a => a.UserId == user.Id && a.IsConfirmed, cancellationToken);

        bool setupRequired = enforce && !user.IsAuthenticatorEnabled && !hasConfiguredAuthenticator;

        var response = new RefreshAccessTokenResponse(accessToken, newRefresh.Token, setupRequired);
        return Result.Success(response);
    }
}


