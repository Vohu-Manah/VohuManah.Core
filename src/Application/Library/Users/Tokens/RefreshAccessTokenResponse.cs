namespace VohuManah.Application.Library.Users.Tokens;

public sealed record RefreshAccessTokenResponse(
    string AccessToken,
    string RefreshToken,
    bool AuthenticatorSetupRequired);

