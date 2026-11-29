namespace VohuManah.Domain.Users;

public sealed class RecoveryCode
{
    public long Id { get; set; }
    public long UserId { get; set; }
    public string CodeHash { get; set; } = string.Empty;
    public DateTime CreatedAtUtc { get; set; }
    public DateTime? UsedAtUtc { get; set; }
}
