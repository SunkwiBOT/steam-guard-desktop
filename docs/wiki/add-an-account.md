# Add an account

The **+** button offers three ways.

<a name="trade-holds"></a>

> [!WARNING]
> Steam limits the trades and the market of an account whose authenticator changes. These are its
> rules, the same with its own app, and neither this app nor Steam Support can lift them.

| What you do | What Steam does |
| --- | --- |
| Link a new authenticator | Holds the trades and market listings of the first **7 days** for up to **15 days**. If the account had no Steam Guard at all, not even by e-mail, blocks trades and the market for **15 days** instead. |
| Transfer the existing one | Blocks trades and the market for **2 days**. |
| Remove it | Blocks trades and the market for **15 days**. |
| Import a `.maFile` or a backup | Nothing: the authenticator stays the same. |

Steam's own pages: [the Mobile Authenticator](https://help.steampowered.com/en/faqs/view/7EFD-3CAE-64D3-1C31),
[trading and market restrictions](https://help.steampowered.com/en/faqs/view/451E-96B3-D194-50FC),
[trade and market holds](https://help.steampowered.com/en/faqs/view/34A1-EA3F-83ED-54AB).

## Link a new authenticator

1. Sign in with the account's password.
2. Write down the recovery code the app shows.
3. Type the code Steam sends by SMS or e-mail.

If you close the app before the last step, the account stays in the list as **pending**: open it to
finish.

  <img src="../media/en/add-account.avif" alt="Linking a new authenticator: sign-in, the e-mail code, the SMS code, then the new account's page">

If the account already has an authenticator elsewhere, transfer it with an SMS code, or remove it
with its recovery code. A transfer needs a phone number on the Steam account.

## Import a `.maFile`

The format of Steam Desktop Authenticator, which other tools write too. If its files are encrypted, the
app asks for their passkey, and `manifest.json` must be in the same folder as the `.maFile`. It must
also be there when the app says that the file does not contain a Steam ID.

  <img src="../media/en/import-mafile.avif" alt="A .maFile chosen and imported, then the account's page">

## Import a backup

A `.steamguard` file from this app or from [Steam Account Switcher](https://github.com/SunkwiBOT/steam-account-switcher): see
[Vault & backups](vault-and-backups.md#backups).
