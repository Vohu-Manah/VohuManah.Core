using VohuManah.Application.Abstractions.Authentication;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Application.Abstractions.HumanVerification;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using Microsoft.Extensions.Configuration;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Users.Login;

internal sealed class LoginLibraryUserCommandHandler(
    IApplicationDbContext dbContext,
    ILibraryTokenProvider tokenProvider,
    IPasswordHasher passwordHasher,
    IConfiguration configuration,
    IHumanVerificationService humanVerification) : ICommandHandler<LoginLibraryUserCommand, LoginLibraryUserResponse>
{
    public async Task<Result<LoginLibraryUserResponse>> Handle(LoginLibraryUserCommand command, CancellationToken cancellationToken)
    {
        if (string.IsNullOrEmpty(command.HumanVerifyToken) ||
            !await humanVerification.ConfirmTokenValidAsync(command.HumanVerifyToken, cancellationToken))
        {
            return Result.Failure<LoginLibraryUserResponse>(HumanVerifyErrors.InvalidOrExpired);
        }

        DbSet<VohuManah.Domain.Users.User> users = dbContext.LibraryUsers;

        string loginInput = command.UserName.Trim();
        VohuManah.Domain.Users.User? user = await users
            .FirstOrDefaultAsync(u => u.UserName == loginInput || (u.Email != null && u.Email == loginInput), cancellationToken);

        if (user == null || !passwordHasher.Verify(command.Password.Trim(), user.Password))
        {
            return Result.Failure<LoginLibraryUserResponse>(UserErrors.InvalidCredentials);
        }

        string token = await tokenProvider.CreateAsync(user, cancellationToken);

        bool enforce = configuration.GetValue<bool>("Authenticator:Enforce", true);

        bool hasConfiguredAuthenticator = await dbContext.UserAuthenticators
            .AnyAsync(a => a.UserId == user.Id && a.IsConfirmed, cancellationToken);

        bool setupRequired = enforce && !user.IsAuthenticatorEnabled && !hasConfiguredAuthenticator;
        bool requiresTwoFactor = user.IsAuthenticatorEnabled;

        int refreshDays = configuration.GetValue<int>("Jwt:RefreshTokenDays", 7);

        RefreshToken refresh = new RefreshToken
        {
            UserName = user.UserName,
            Token = Guid.NewGuid().ToString("N"),
            ExpiresAtUtc = DateTime.UtcNow.AddDays(refreshDays)
        };
        dbContext.RefreshTokens.Add(refresh);
        await dbContext.SaveChangesAsync(cancellationToken);

        LoginLibraryUserResponse response;

        if (requiresTwoFactor)
        {
            string challengeToken = await tokenProvider.CreateTwoFactorChallengeAsync(user, cancellationToken);
            response = new LoginLibraryUserResponse
            {
                UserName = user.UserName,
                FullName = $"{user.Name} {user.LastName}",
                AccessToken = challengeToken,
                RefreshToken = null,
                AuthenticatorSetupRequired = false,
                RequiresTwoFactor = true,
                MustChangePassword = user.MustChangePassword
            };
        }
        else
        {
            response = new LoginLibraryUserResponse
            {
                UserName = user.UserName,
                FullName = $"{user.Name} {user.LastName}",
                AccessToken = token,
                RefreshToken = refresh.Token,
                AuthenticatorSetupRequired = setupRequired,
                MustChangePassword = user.MustChangePassword
            };
        }

        return Result.Success(response);
    }
}


