using FluentValidation;

namespace VohuManah.Application.Library.Authenticator.Confirm;

internal sealed class ConfirmAuthenticatorCommandValidator : AbstractValidator<ConfirmAuthenticatorCommand>
{
    public ConfirmAuthenticatorCommandValidator()
    {
        RuleFor(c => c.Code)
            .NotEmpty().WithMessage("کد تأیید الزامی است")
            .Length(6).WithMessage("کد تأیید باید ۶ رقم باشد");
    }
}
