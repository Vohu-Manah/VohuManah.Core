namespace VohuManah.Application.Abstractions.Authenticator;

public sealed record TotpEnrollment(
    string Base32Secret,
    string OtpAuth,
    string ManualKey,
    string Issuer,
    string AccountName);
