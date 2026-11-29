using VohuManah.SharedKernel;

namespace VohuManah.Domain.Users;

public sealed class User : Entity
{
    public long Id { get; set; }
    public string UserName { get; set; } = string.Empty;
    public string Password { get; set; } = string.Empty;
    public string Name { get; set; } = string.Empty;
    public string LastName { get; set; } = string.Empty;
    public string? Email { get; set; }
    public string? PhoneNumber { get; set; }
    public bool IsAuthenticatorEnabled { get; set; }
    public bool MustChangePassword { get; set; }
}


