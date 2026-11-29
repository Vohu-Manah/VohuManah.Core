namespace VohuManah.Application.Abstractions.Authenticator;

public interface IResetTokenService
{
    string GenerateToken();
    string HashToken(string token);
}
