using System;
using VohuManah.Application.Abstractions.Data;
using VohuManah.Domain.AppSettings;
using VohuManah.Domain.Attachments;
using VohuManah.Domain.Books;
using VohuManah.Domain.Cities;
using VohuManah.Domain.Gaps;
using VohuManah.Domain.Languages;
using VohuManah.Domain.Manuscripts;
using VohuManah.Domain.Menu;
using VohuManah.Domain.PublicationTypes;
using VohuManah.Domain.Publications;
using VohuManah.Domain.Publishers;
using VohuManah.Domain.Subjects;
using VohuManah.Domain.Users;
using VohuManah.Domain.Visits;
using VohuManah.Infrastructure.Database.Seeds;
using Microsoft.EntityFrameworkCore;

namespace VohuManah.Infrastructure.Database;

public sealed class ApplicationDbContext : DbContext, IApplicationDbContext
{
    public ApplicationDbContext(DbContextOptions<ApplicationDbContext> options)
        : base(options)
    {
        
        
        Database.SetCommandTimeout(TimeSpan.FromMinutes(15));
    }

    public DbSet<User> LibraryUsers { get; set; }
    public DbSet<Book> Books { get; set; }
    public DbSet<City> Cities { get; set; }
    public DbSet<Language> Languages { get; set; }
    public DbSet<Subject> Subjects { get; set; }
    public DbSet<Publisher> Publishers { get; set; }
    public DbSet<Publication> Publications { get; set; }
    public DbSet<PublicationType> PublicationTypes { get; set; }
    public DbSet<Manuscript> Manuscripts { get; set; }
    public DbSet<Gap> Gaps { get; set; }
    public DbSet<Settings> Settings { get; set; }
    public DbSet<Role> Roles { get; set; }
    public DbSet<UserRole> UserRoles { get; set; }
    public DbSet<RolePermission> RolePermissions { get; set; }
    public DbSet<RefreshToken> RefreshTokens { get; set; }
    public DbSet<UserAuthenticator> UserAuthenticators { get; set; }
    public DbSet<RecoveryCode> RecoveryCodes { get; set; }
    public DbSet<PasswordResetToken> PasswordResetTokens { get; set; }
    public DbSet<Attachment> Attachments { get; set; }
    public DbSet<UserSettings> UserSettings { get; set; }
    public DbSet<AppInfo> AppInfos { get; set; }
    public DbSet<MenuItem> MenuItems { get; set; }
    public DbSet<VisitLog> VisitLogs { get; set; }

    protected override void OnModelCreating(ModelBuilder modelBuilder)
    {
        modelBuilder.ApplyConfigurationsFromAssembly(typeof(ApplicationDbContext).Assembly);
        LibrarySeedData.SeedData(modelBuilder);

        base.OnModelCreating(modelBuilder);
    }
}
