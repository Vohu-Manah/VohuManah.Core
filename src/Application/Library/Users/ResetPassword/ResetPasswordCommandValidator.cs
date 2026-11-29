using FluentValidation;

namespace VohuManah.Application.Library.Users.ResetPassword;

internal sealed class ResetPasswordCommandValidator : AbstractValidator<ResetPasswordCommand>
{
    public ResetPasswordCommandValidator()
    {
        RuleFor(c => c.ResetToken)
            .NotEmpty().WithMessage("کد احراز هویت الزامی است");

        RuleFor(c => c.NewPassword)
            .NotEmpty().WithMessage("رمز عبور جدید الزامی است")
            .MinimumLength(8).WithMessage("رمز عبور باید حداقل ۸ کاراکتر باشد");
    }
}
