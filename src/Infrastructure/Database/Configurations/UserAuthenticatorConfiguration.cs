using VohuManah.Domain.Users;
using Microsoft.EntityFrameworkCore;
using Microsoft.EntityFrameworkCore.Metadata.Builders;

namespace VohuManah.Infrastructure.Database.Configurations;

internal sealed class UserAuthenticatorConfiguration : IEntityTypeConfiguration<UserAuthenticator>
{
    public void Configure(EntityTypeBuilder<UserAuthenticator> builder)
    {
        builder.HasKey(a => a.Id);
        builder.Property(a => a.Id).ValueGeneratedOnAdd();
        builder.Property(a => a.UserId).IsRequired();
        builder.Property(a => a.EncryptedSecret).IsRequired().HasMaxLength(512);
        builder.Property(a => a.IsConfirmed).IsRequired();
        builder.Property(a => a.CreatedAtUtc).IsRequired();
        builder.Property(a => a.ConfirmedAtUtc);
        builder.Property(a => a.LastUsedTimeStep);
        builder.Property(a => a.FailedAttempts).IsRequired();
        builder.Property(a => a.LockedUntilUtc);
        builder.HasIndex(a => a.UserId).IsUnique();
        builder.ToTable("UserAuthenticator", "dbo");
    }
}
