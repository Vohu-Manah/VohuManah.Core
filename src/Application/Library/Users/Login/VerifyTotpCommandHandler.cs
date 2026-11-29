using VohuManah.Application.Abstractions.Authentication;
using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Users.Login;

internal sealed class VerifyTotpCommandHandler(
    ILibraryTokenProvider tokenProvider,
    IAuthenticatorService authenticatorService,
    IApplicationDbContext dbContext) : ICommandHandler<VerifyTotpCommand, LoginLibraryUserResponse>
{
    public async Task<Result<LoginLibraryUserResponse>> Handle(VerifyTotpCommand command, CancellationToken cancellationToken)
    {
        if (!tokenProvider.TryGetUserIdFromChallenge(command.ChallengeToken, out long userId))
            return Result.Failure<LoginLibraryUserResponse>(UserAuthenticatorErrors.InvalidOrExpiredReset);

        Result verifyResult = await authenticatorService.VerifyCodeAsync(userId, command.Code, cancellationToken);
        if (verifyResult.IsFailure)
            return Result.Failure<LoginLibraryUserResponse>(verifyResult.Error);

        var user = await dbContext.LibraryUsers.FirstOrDefaultAsync(u => u.Id == userId, cancellationToken);
        if (user == null)
            return Result.Failure<LoginLibraryUserResponse>(UserErrors.NotFound(userId));

        string token = await tokenProvider.CreateAsync(user, cancellationToken);
        int refreshDays = 7;

        RefreshToken refresh = new RefreshToken
        {
            UserName = user.UserName,
            Token = Guid.NewGuid().ToString("N"),
            ExpiresAtUtc = DateTime.UtcNow.AddDays(refreshDays)
        };
        dbContext.RefreshTokens.Add(refresh);
        await dbContext.SaveChangesAsync(cancellationToken);

        LoginLibraryUserResponse response = new LoginLibraryUserResponse
        {
            UserName = user.UserName,
            FullName = $"{user.Name} {user.LastName}",
            AccessToken = token,
            RefreshToken = refresh.Token,
            AuthenticatorSetupRequired = false,
            RequiresTwoFactor = false
        };

        return Result.Success(response);
    }
}
