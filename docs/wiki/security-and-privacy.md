# Security & privacy

- **Your Steam password is never stored.** Only the session Steam gives back is, in the vault.
- **The secrets** are encrypted once you set a vault password (Argon2id, AES-256-GCM). Without one,
  anyone who can read the database file can read them. An authenticator on the computer you play on
  protects you less than a separate phone: malware there can take both your password and your
  codes.
- **The list of accounts is not encrypted**, even with a vault password: Steam IDs, profile names,
  avatars, folders and settings can be read in the database and its backups.
- **The logs** hold the actions, their duration and, for an error, its code and its technical cause.
  Passwords, codes, tokens and account names are never written. A server also writes the IP address a
  wrong password came from.
- **On the network**, the app only talks to:
  - Steam (`api.steampowered.com`, `steamcommunity.com` and the servers of its avatars);
  - GitHub (`github.com`, `api.github.com` and its download servers, `*.githubusercontent.com`), for
    updates and their notes.
- Steam's mobile API is not officially documented: it may change or stop working.

## On a server

Two passwords protect a [server](install.md#on-a-server): one opens the page, the other opens the vault.

- **The vault is open for everyone at once.** While it is unlocked, anyone signed in to the page reads
  the codes and answers the confirmations, exports every authenticator to a file of their own, reads the
  recovery codes and can remove an authenticator: locking the vault afterwards does not take a copy
  back. Locked, it still shows them the list of accounts.
- **Wrong passwords make everyone wait.** After five wrong vault passwords, the vault refuses every
  password for 30 seconds, then longer each time, up to five minutes. After five wrong server
  passwords, the address they came from waits 30 seconds. Behind a reverse proxy or Home Assistant, all
  visitors share one address: anyone who can reach the page, signed in or not, can make the others wait.
- **Someone signed in can keep the vault closed** by failing on purpose after each wait. To throw them
  out, change the server password and restart the server: every session ends, and the vault counts from
  zero again. In Home Assistant, also turn off **Skip password for ingress** if it is on.
- **Someone signed in can replace a locked vault** with an empty one, through **Forgotten password?**.
  They read nothing: the old one stays encrypted, in a file beside the database. But the new vault opens
  with a password they chose. If yours is suddenly empty or refuses your password, throw them out as
  above, then lock it and use **Forgotten password?** yourself before you import a backup. The log says
  `status=vault_replaced` each time.
- **Without HTTPS, your network sees everything**: both passwords, the codes and the session. See
  [how to add it](install.md#open-it-from-another-device).
- **Other services under the same name receive the session.** A browser sends it to every port of that
  name. Open the page at a name that serves nothing else, or trust what does.
- **In Home Assistant, the page shares the address of Home Assistant.** A custom card, or the page of
  another app, can use Steam Guard as you while you are signed in, and read what you type in it. Only
  install those you trust.
- **A backup always has a password**: a server never exports your secrets in clear.
- **Whoever controls the machine controls the app**, and can record the vault password when you type
  it. The vault protects a stolen disk or a copied backup, not a machine someone else runs.

Found a vulnerability? See [SECURITY.md](../../SECURITY.md).
