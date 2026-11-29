using System;
using System.Security.Cryptography;
using VohuManah.Application.Abstractions.Authenticator;

namespace VohuManah.Infrastructure.Authenticator;

[System.Diagnostics.CodeAnalysis.SuppressMessage("Security", "CA5350", Justification = "TOTP/RFC 6238 mandates HMAC-SHA1 for the default algorithm.")]
internal sealed class TotpService : ITotpService
{
    private const int CodeLength = 6;
    private const int TimeStepSeconds = 30;
    private const int timeStepWindow = 1;
    private const string DefaultIssuer = "VohuManah";

    public TotpEnrollment CreateEnrollment(string accountName)
    {
        string secret = Base32Encode(RandomNumberGenerator.GetBytes(20));
        string safeIssuer = Uri.EscapeDataString(DefaultIssuer);
        string safeAccount = Uri.EscapeDataString(accountName);
        string uri = $"otpauth://totp/{safeIssuer}:{safeAccount}?secret={secret}&issuer={safeIssuer}&algorithm=SHA1&digits={CodeLength}&period={TimeStepSeconds}";
        return new TotpEnrollment(secret, uri, secret, safeIssuer, accountName);
    }

    public bool TryVerify(string base32Secret, string code, long? lastUsedTimeStep, out long matchedTimeStep)
    {
        matchedTimeStep = 0;
        if (string.IsNullOrWhiteSpace(code) || string.IsNullOrWhiteSpace(base32Secret)) return false;

        long step = GetCurrentTimeStep();
        byte[] key = Base32Decode(base32Secret);

        for (long offset = -timeStepWindow; offset <= timeStepWindow; offset++)
        {
            long candidate = step + offset;
            if (lastUsedTimeStep.HasValue && candidate <= lastUsedTimeStep.Value) continue;
            if (GenerateCode(key, candidate) == code.Trim())
            {
                matchedTimeStep = candidate;
                return true;
            }
        }

        return false;
    }

    public long GetCurrentTimeStep() => DateTimeOffset.UtcNow.ToUnixTimeSeconds() / TimeStepSeconds;

    private static string GenerateCode(byte[] key, long counter)
    {
        byte[] counterBytes = new byte[8];
        ulong c = (ulong)counter;
        for (int i = 7; i >= 0; i--)
        {
            counterBytes[i] = (byte)(c & 0xFF);
            c >>= 8;
        }
        using var hmac = new HMACSHA1(key);
        byte[] hash = hmac.ComputeHash(counterBytes);
        int offset = hash[^1] & 0x0F;
        int bin = ((hash[offset] & 0x7F) << 24)
                | ((hash[offset + 1] & 0xFF) << 16)
                | ((hash[offset + 2] & 0xFF) << 8)
                | (hash[offset + 3] & 0xFF);
        return (bin % 1_000_000).ToString("D6");
    }

    internal static string Base32Encode(byte[] data)
    {
        const string Alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        var result = new System.Text.StringBuilder();
        int bits = 0, value = 0;
        foreach (byte b in data)
        {
            value = (value << 8) | b;
            bits += 8;
            while (bits >= 5)
            {
                result.Append(Alphabet[(value >> (bits - 5)) & 31]);
                bits -= 5;
            }
        }
        if (bits > 0) result.Append(Alphabet[(value << (5 - bits)) & 31]);
        return result.ToString();
    }

    internal static byte[] Base32Decode(string input)
    {
        const string Alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        string cleaned = input.ToUpperInvariant().Replace(" ", "").Replace("-", "");
        var bytes = new System.Collections.Generic.List<byte>();
        int bits = 0, value = 0;
        foreach (char ch in cleaned)
        {
            if (ch == '=') break;
            int idx = Alphabet.IndexOf(ch);
            if (idx < 0) continue;
            value = (value << 5) | idx;
            bits += 5;
            if (bits >= 8)
            {
                bytes.Add((byte)((value >> (bits - 8)) & 0xFF));
                bits -= 8;
            }
        }
        return bytes.ToArray();
    }
}
