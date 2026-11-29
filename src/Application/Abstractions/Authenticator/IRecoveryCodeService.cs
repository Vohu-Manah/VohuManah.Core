namespace VohuManah.Application.Abstractions.Authenticator;

public interface IRecoveryCodeService
{
    IReadOnlyList<string> GenerateCodes();
    string HashCode(string code);
    bool VerifyCode(string codeHash, string code);
}
