using VohuManah.Application.Abstractions.Messaging;
using System.ComponentModel.DataAnnotations;

namespace VohuManah.Application.Library.Users.ResetPassword;

public sealed record RequestPasswordResetCommand(
    [Display(Name = "نام کاربری")] string UserId) : ICommand<RequestPasswordResetResponse>;
