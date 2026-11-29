using VohuManah.Application.Abstractions.Messaging;
using System.ComponentModel.DataAnnotations;

namespace VohuManah.Application.Library.Users.ResetPassword;

public sealed record ResetPasswordCommand(
    [Display(Name = "کد احراز هویت")] string ResetToken,
    [Display(Name = "رمز عبور جدید")] string NewPassword) : ICommand;
