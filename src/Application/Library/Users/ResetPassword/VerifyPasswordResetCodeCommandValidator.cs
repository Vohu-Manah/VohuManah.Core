using FluentValidation;

namespace VohuManah.Application.Library.Users.ResetPassword;

internal sealed class VerifyPasswordResetCodeCommandValidator : AbstractValidator<VerifyPasswordResetCodeCommand>
{
    public VerifyPasswordResetCodeCommandValidator()
    {
        RuleFor(c => c.UserId)
            .NotEmpty().WithMessage("نام کاربری الزامی است");

        RuleFor(c => c.Code)
            .NotEmpty().WithMessage("کد احراز هویت الزامی است");
    }
}
