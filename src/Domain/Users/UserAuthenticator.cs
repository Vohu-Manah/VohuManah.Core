using VohuManah.SharedKernel;

namespace VohuManah.Domain.Users;

public sealed class UserAuthenticator : Entity
{
    public long Id { get; set; }
    public long UserId { get; set; }
    public string EncryptedSecret { get; set; } = string.Empty;
    public bool IsConfirmed { get; set; }
    public DateTime CreatedAtUtc { get; set; }
    public DateTime? ConfirmedAtUtc { get; set; }
    public long? LastUsedTimeStep { get; set; }
    public int FailedAttempts { get; set; }
    public DateTime? LockedUntilUtc { get; set; }
}
