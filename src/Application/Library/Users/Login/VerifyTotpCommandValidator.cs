using FluentValidation;

namespace VohuManah.Application.Library.Users.Login;

internal sealed class VerifyTotpCommandValidator : AbstractValidator<VerifyTotpCommand>
{
    public VerifyTotpCommandValidator()
    {
        RuleFor(c => c.ChallengeToken)
            .NotEmpty().WithMessage("توکن معتبر نیست");
        RuleFor(c => c.Code)
            .NotEmpty().WithMessage("کد تأیید را بنویسید");
    }
}
