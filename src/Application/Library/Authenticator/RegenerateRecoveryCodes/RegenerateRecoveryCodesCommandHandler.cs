using VohuManah.Application.Abstractions.Authenticator;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Application.Abstractions.Messaging;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using VohuManah.SharedKernel;

namespace VohuManah.Application.Library.Authenticator.RegenerateRecoveryCodes;

internal sealed class RegenerateRecoveryCodesCommandHandler(
    IApplicationDbContext dbContext,
    IRecoveryCodeService recoveryCodeService) : ICommandHandler<RegenerateRecoveryCodesCommand, RegenerateRecoveryCodesResponse>
{
    private readonly IApplicationDbContext _dbContext = dbContext;
    private readonly IRecoveryCodeService _recoveryCodeService = recoveryCodeService;

    public async Task<Result<RegenerateRecoveryCodesResponse>> Handle(RegenerateRecoveryCodesCommand command, CancellationToken cancellationToken)
    {
        var existing = await _dbContext.RecoveryCodes
            .Where(c => c.UserId == command.UserId)
            .ToListAsync(cancellationToken);

        _dbContext.RecoveryCodes.RemoveRange(existing);

        IReadOnlyList<string> codes = _recoveryCodeService.GenerateCodes();

        foreach (string code in codes)
        {
            _dbContext.RecoveryCodes.Add(new RecoveryCode
            {
                UserId = command.UserId,
                CodeHash = _recoveryCodeService.HashCode(code),
                CreatedAtUtc = DateTime.UtcNow
            });
        }

        await _dbContext.SaveChangesAsync(cancellationToken);

        return Result.Success(new RegenerateRecoveryCodesResponse(codes));
    }
}
