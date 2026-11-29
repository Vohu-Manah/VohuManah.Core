using VohuManah.Application.Abstractions.Messaging;
using System.ComponentModel.DataAnnotations;

namespace VohuManah.Application.Library.Users.Login;

public sealed record VerifyTotpCommand(
    [Display(Name = "توکن")] string ChallengeToken,
    [Display(Name = "کد تأیید")] string Code) : ICommand<LoginLibraryUserResponse>;
