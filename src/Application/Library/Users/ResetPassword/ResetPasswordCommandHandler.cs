using VohuManah.Application.Abstractions.Authentication;
using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Users.ResetPassword;

internal sealed class ResetPasswordCommandHandler(
    IApplicationDbContext dbContext,
    IPasswordHasher passwordHasher,
    IResetTokenService resetTokenService) : ICommandHandler<ResetPasswordCommand>
{
    private readonly IApplicationDbContext _dbContext = dbContext;
    private readonly IPasswordHasher _passwordHasher = passwordHasher;
    private readonly IResetTokenService _resetTokenService = resetTokenService;

    public async Task<Result> Handle(ResetPasswordCommand command, CancellationToken cancellationToken)
    {
        string tokenHash = _resetTokenService.HashToken(command.ResetToken);

        var token = await _dbContext.PasswordResetTokens
            .FirstOrDefaultAsync(t => t.TokenHash == tokenHash && t.UsedAtUtc == null, cancellationToken);

        if (token == null || token.ExpiresAtUtc < DateTime.UtcNow)
        {
            return Result.Failure(UserErrors.InvalidResetCode);
        }

        var user = await _dbContext.LibraryUsers
            .FirstOrDefaultAsync(u => u.Id == token.UserId, cancellationToken);

        if (user == null)
        {
            return Result.Failure(UserErrors.NotFound(token.UserId));
        }

        user.Password = _passwordHasher.Hash(command.NewPassword);
        user.MustChangePassword = false;
        token.UsedAtUtc = DateTime.UtcNow;

        await _dbContext.SaveChangesAsync(cancellationToken);

        return Result.Success();
    }
}
