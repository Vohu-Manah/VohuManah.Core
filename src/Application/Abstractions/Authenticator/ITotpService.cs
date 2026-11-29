namespace VohuManah.Application.Abstractions.Authenticator;

public interface ITotpService
{
    TotpEnrollment CreateEnrollment(string accountName);
    bool TryVerify(string base32Secret, string code, long? lastUsedTimeStep, out long matchedTimeStep);
    long GetCurrentTimeStep();
}
