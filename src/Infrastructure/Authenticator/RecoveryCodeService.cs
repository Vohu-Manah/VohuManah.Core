using System;
using System.Security.Cryptography;
using System.Text;
using VohuManah.Application.Abstractions.Authenticator;

namespace VohuManah.Infrastructure.Authenticator;

internal sealed class RecoveryCodeService : IRecoveryCodeService
{
    private const int CodeCount = 10;
    private const int CodeLength = 6;

    public IReadOnlyList<string> GenerateCodes()
    {
        var codes = new List<string>(CodeCount);
        for (int i = 0; i < CodeCount; i++)
        {
            codes.Add(GenerateSingleCode());
        }
        return codes;
    }

    public string HashCode(string code) => Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(code)));

    public bool VerifyCode(string codeHash, string code) => string.Equals(codeHash, HashCode(code), StringComparison.OrdinalIgnoreCase);

    private static string GenerateSingleCode()
    {
        byte[] bytes = RandomNumberGenerator.GetBytes(4);
        long value = BitConverter.ToUInt32(bytes, 0) % 1_000_000;
        return value.ToString($"D{CodeLength}");
    }
}
