using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Users.ResetPassword;

internal sealed class RequestPasswordResetCommandHandler(
    IApplicationDbContext dbContext) : ICommandHandler<RequestPasswordResetCommand, RequestPasswordResetResponse>
{
    private readonly IApplicationDbContext _dbContext = dbContext;

    public async Task<Result<RequestPasswordResetResponse>> Handle(RequestPasswordResetCommand command, CancellationToken cancellationToken)
    {
        var user = await _dbContext.LibraryUsers
            .FirstOrDefaultAsync(u => u.UserName == command.UserId || u.Email == command.UserId, cancellationToken);

        if (user == null)
        {
            return Result.Failure<RequestPasswordResetResponse>(UserErrors.NotFound(command.UserId));
        }

        return Result.Success(new RequestPasswordResetResponse(true));
    }
}

