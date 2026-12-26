# How it works

A Steam Guard code is computed from the authenticator's shared secret and the time, both on your
computer: nothing is sent to make one. The app measures the difference between this computer's clock
and Steam's every 15 minutes and corrects for it.

Confirmations and sign-ins go through Steam's mobile API, with the account's own session, as the Steam
mobile app does, and never through another server. The app renews that session by itself; when Steam
refuses, the account asks you to [sign in again](codes-and-confirmations.md#sign-in-again).
