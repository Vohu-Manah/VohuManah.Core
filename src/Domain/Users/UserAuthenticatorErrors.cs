using VohuManah.SharedKernel;

namespace VohuManah.Domain.Users;

public static class UserAuthenticatorErrors
{
    public static readonly Error SetupRequired = Error.Failure(
        "Authenticator.SetupRequired",
        "برای استفاده از سیستم باید ابتدا برنامه احراز هویت را راه\u200Cاندازی کنید");

    public static readonly Error NotConfigured = Error.NotFound(
        "Authenticator.NotConfigured",
        "برای این کاربر برنامه احراز هویت پیکربندی نشده است");

    public static readonly Error AlreadyConfigured = Error.Conflict(
        "Authenticator.AlreadyConfigured",
        "برنامه احراز هویت این کاربر قبلاً راه\u200Cاندازی شده است");

    public static readonly Error InvalidCode = Error.Failure(
        "Authenticator.InvalidCode",
        "کد واردشده صحیح نیست");

    public static readonly Error Locked = Error.Failure(
        "Authenticator.Locked",
        "حساب به دلیل تلاش\u200Cهای ناموفق موقتاً قفل شده است");

    public static readonly Error InvalidOrExpiredReset = Error.Failure(
        "Reset.InvalidOrExpired",
        "جلسه ورود منقضی شده است؛ دوباره وارد شوید");
}
