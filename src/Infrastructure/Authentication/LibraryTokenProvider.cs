using System.Threading;
using System;
using VohuManah.Application.Abstractions.Authentication;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using Microsoft.Extensions.Configuration;
using Microsoft.IdentityModel.Tokens;
using System.Globalization;
using System.IdentityModel.Tokens.Jwt;
using System.Security.Claims;
using System.Text;

namespace VohuManah.Infrastructure.Authentication;

internal sealed class LibraryTokenProvider(
    IConfiguration configuration,
    IApplicationDbContext dbContext) : ILibraryTokenProvider
{
    public async Task<string> CreateAsync(User user, CancellationToken ct)
    {
        bool enforce = configuration.GetValue<bool>("Authenticator:Enforce", true);

        bool hasConfiguredAuthenticator = await dbContext.UserAuthenticators
            .AnyAsync(a => a.UserId == user.Id && a.IsConfirmed, ct);

        bool setupRequired = enforce && !user.IsAuthenticatorEnabled && !hasConfiguredAuthenticator;
        return await CreateAsync(user, setupRequired, ct);
    }

    public async Task<string> CreateAsync(User user, bool setupRequired, CancellationToken ct)
    {
        var userRoles = await dbContext.UserRoles
            .Where(ur => ur.UserId == user.Id)
            .Select(ur => ur.RoleId)
            .ToListAsync(ct);

        var roles = await dbContext.Roles
            .Where(r => userRoles.Contains(r.Id))
            .Select(r => r.Name)
            .ToListAsync(ct);

        var claims = new List<Claim>
        {
            new Claim(JwtRegisteredClaimNames.Sub, user.Id.ToString()),
            new Claim("userName", user.UserName),
            new Claim("name", user.Name),
            new Claim("lastName", user.LastName)
        };

        if (setupRequired)
        {
            claims.Add(new Claim(AuthenticatorClaimTypes.SetupRequired, "true"));
        }

        claims.AddRange(roles.Select(r => new Claim(ClaimTypes.Role, r)));

        var key = new SymmetricSecurityKey(Encoding.UTF8.GetBytes(configuration["Jwt:Secret"]!));
        var creds = new SigningCredentials(key, SecurityAlgorithms.HmacSha256);

        var token = new JwtSecurityToken(
            issuer: configuration["Jwt:Issuer"],
            audience: configuration["Jwt:Audience"],
            claims: claims,
            expires: DateTime.UtcNow.AddMinutes(int.Parse(configuration["Jwt:ExpirationInMinutes"]!, CultureInfo.InvariantCulture)),
            signingCredentials: creds);

        return new JwtSecurityTokenHandler().WriteToken(token);
    }

    public async Task<string> CreateTwoFactorChallengeAsync(User user, CancellationToken ct)
    {
        var claims = new List<Claim>
        {
            new Claim(JwtRegisteredClaimNames.Sub, user.Id.ToString()),
            new Claim("userName", user.UserName),
            new Claim(AuthenticatorClaimTypes.TwoFactorRequired, "true")
        };

        var key = new SymmetricSecurityKey(Encoding.UTF8.GetBytes(configuration["Jwt:Secret"]!));
        var creds = new SigningCredentials(key, SecurityAlgorithms.HmacSha256);

        var token = new JwtSecurityToken(
            issuer: configuration["Jwt:Issuer"],
            audience: configuration["Jwt:Audience"],
            claims: claims,
            expires: DateTime.UtcNow.AddMinutes(10),
            signingCredentials: creds);

        return new JwtSecurityTokenHandler().WriteToken(token);
    }

    public bool TryGetUserIdFromChallenge(string challengeToken, out long userId)
    {
        userId = 0;
        try
        {
            var tokenHandler = new JwtSecurityTokenHandler();
            var key = new SymmetricSecurityKey(Encoding.UTF8.GetBytes(configuration["Jwt:Secret"]!));
            var parameters = new TokenValidationParameters
            {
                ValidateIssuerSigningKey = true,
                IssuerSigningKey = key,
                ValidateIssuer = true,
                ValidIssuer = configuration["Jwt:Issuer"],
                ValidateAudience = true,
                ValidAudience = configuration["Jwt:Audience"],
                ValidateLifetime = true,
                ClockSkew = TimeSpan.FromMinutes(1)
            };

            var principal = tokenHandler.ValidateToken(challengeToken, parameters, out _);
            bool hasChallenge = principal.HasClaim(c => c.Type == AuthenticatorClaimTypes.TwoFactorRequired);
            var sub = principal.FindFirst(ClaimTypes.NameIdentifier)?.Value;
            if (!hasChallenge || sub == null || !long.TryParse(sub, out userId))
                return false;

            return true;
        }
        catch
        {
            return false;
        }
    }
}


