namespace VohuManah.Application.Abstractions.Authenticator;

public interface ISecretProtector
{
    string Protect(string plaintext);
    string Unprotect(string protectedValue);
}
