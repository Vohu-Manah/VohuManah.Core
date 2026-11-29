using VohuManah.Domain.Users;

namespace VohuManah.Application.Abstractions.Authentication;

public interface ILibraryTokenProvider
{
    Task<string> CreateAsync(User user, CancellationToken ct);
    Task<string> CreateAsync(User user, bool setupRequired, CancellationToken ct);
    Task<string> CreateTwoFactorChallengeAsync(User user, CancellationToken ct);
    bool TryGetUserIdFromChallenge(string challengeToken, out long userId);
}


