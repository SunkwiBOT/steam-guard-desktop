# Vault & backups

## Vault

Every secret is in one local vault. It is not encrypted until you set a password; the password
encrypts it with Argon2id and AES-256-GCM. The app then asks for it at each start, and locks the vault
again after the delay you choose in **Settings › Vault**. While it is locked, the cards still show the
accounts, without their codes.

[On a server](install.md#on-a-server), that password is mandatory and has 12 characters or more:
nothing can be added before it is set, and it can be changed but not removed.

A forgotten vault password cannot be recovered. After a wrong one, **Forgotten password?** starts a new,
empty vault with a new password. Your authenticators come back only from a [backup](#backups), a
`.maFile` or [a new link](add-an-account.md); folders and settings stay. The old vault is kept in
[the data folder](install.md#your-data), in a file ending in `.bak` that only the old password opens,
and that no version of the app reads back yet.

If the app says that the vault is damaged, choose a new vault password, then import a backup. The damaged
vault is kept aside. If the whole database is damaged, the app starts a new one and keeps the old file
beside it, ending in `.bak`. A password you set later does not protect that file: delete it once your
accounts are back.

  <img src="../media/en/vault.avif" alt="A vault password added, the vault locked, then unlocked with the password">

## Backups

Export one authenticator or all of them to a single `.steamguard` file. It has its own password,
separate from the vault's, or none if you choose so (never on a server, where a backup always has
one). Import it on any supported system, or in
[Steam Account Switcher](https://github.com/SunkwiBOT/steam-account-switcher): the missing authenticators are added, the existing ones are kept.

  <img src="../media/en/backup.avif" alt="Every authenticator exported with a backup password, then a backup imported: one account added">
