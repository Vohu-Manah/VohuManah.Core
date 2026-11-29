using System;
using System.Security.Cryptography;
using System.Text;
using Microsoft.Extensions.Configuration;
using VohuManah.Application.Abstractions.Authenticator;

namespace VohuManah.Infrastructure.Authenticator;

internal sealed class SecretProtector : ISecretProtector
{
    private readonly byte[] _key;

    public SecretProtector(IConfiguration configuration)
    {
        string configured = configuration["Authentication:SecretKey"] ?? configuration["Jwt:Secret"]!;
        _key = SHA256.HashData(Encoding.UTF8.GetBytes(configured));
    }

    public string Protect(string plaintext)
    {
        byte[] plain = Encoding.UTF8.GetBytes(plaintext);
        byte[] nonce = RandomNumberGenerator.GetBytes(12);
        byte[] ciphertext = new byte[plain.Length];
        byte[] tag = new byte[16];
        using var aes = new AesGcm(_key, 16);
        aes.Encrypt(nonce, plain, ciphertext, tag);
        return Convert.ToBase64String(nonce) + "." + Convert.ToBase64String(ciphertext) + "." + Convert.ToBase64String(tag);
    }

    public string Unprotect(string protectedValue)
    {
        string[] parts = protectedValue.Split('.');
        if (parts.Length != 3) throw new CryptographicException("Invalid protected secret format");
        byte[] nonce = Convert.FromBase64String(parts[0]);
        byte[] ciphertext = Convert.FromBase64String(parts[1]);
        byte[] tag = Convert.FromBase64String(parts[2]);
        byte[] plain = new byte[ciphertext.Length];
        using var aes = new AesGcm(_key, 16);
        aes.Decrypt(nonce, ciphertext, tag, plain);
        return Encoding.UTF8.GetString(plain);
    }
}
