using VohuManah.Application.Abstractions.Messaging;

namespace VohuManah.Application.Library.Users.ResetPassword;

public sealed record VerifyPasswordResetCodeCommand(string UserId, string Code) : ICommand<VerifyPasswordResetCodeResponse>;
