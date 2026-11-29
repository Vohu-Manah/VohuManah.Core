using System;
using System.Security.Cryptography;
using System.Text;
using VohuManah.Application.Abstractions.Authenticator;

namespace VohuManah.Infrastructure.Authenticator;

internal sealed class ResetTokenService : IResetTokenService
{
    public string GenerateToken() => Convert.ToBase64String(RandomNumberGenerator.GetBytes(32))
        .TrimEnd('=').Replace('+', '-').Replace('/', '_');

    public string HashToken(string token) => Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(token)));
}
