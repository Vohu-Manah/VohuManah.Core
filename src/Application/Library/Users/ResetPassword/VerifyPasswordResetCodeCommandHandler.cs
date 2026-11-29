using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Users.ResetPassword;

internal sealed class VerifyPasswordResetCodeCommandHandler(
    IApplicationDbContext dbContext,
    IAuthenticatorService authenticatorService,
    IResetTokenService resetTokenService) : ICommandHandler<VerifyPasswordResetCodeCommand, VerifyPasswordResetCodeResponse>
{
    private readonly IApplicationDbContext _dbContext = dbContext;
    private readonly IAuthenticatorService _authenticatorService = authenticatorService;
    private readonly IResetTokenService _resetTokenService = resetTokenService;

    public async Task<Result<VerifyPasswordResetCodeResponse>> Handle(VerifyPasswordResetCodeCommand command, CancellationToken cancellationToken)
    {
        var user = await _dbContext.LibraryUsers
            .FirstOrDefaultAsync(u => u.UserName == command.UserId || u.Email == command.UserId, cancellationToken);

        if (user == null)
        {
            return Result.Failure<VerifyPasswordResetCodeResponse>(UserErrors.NotFound(command.UserId));
        }

        var verifyResult = await _authenticatorService.VerifyCodeAsync(user.Id, command.Code, cancellationToken);
        if (verifyResult.IsFailure)
        {
            return Result.Failure<VerifyPasswordResetCodeResponse>(verifyResult.Error);
        }

        string resetToken = _resetTokenService.GenerateToken();
        string tokenHash = _resetTokenService.HashToken(resetToken);

        var token = new PasswordResetToken
        {
            UserId = user.Id,
            TokenHash = tokenHash,
            ExpiresAtUtc = DateTime.UtcNow.AddMinutes(15),
            CreatedAtUtc = DateTime.UtcNow
        };

        _dbContext.PasswordResetTokens.Add(token);
        await _dbContext.SaveChangesAsync(cancellationToken);

        return Result.Success(new VerifyPasswordResetCodeResponse(resetToken));
    }
}
