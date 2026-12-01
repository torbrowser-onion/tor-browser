# tor-browser

Privacy-hardened onion browser reference (`torproject.org`, **`16.0.3`** stable) combining Tor circuit routing, Snowflake/WebTunnel pluggable transports, and Firefox ESR security isolation.

<p align="center">
<img width="256" height="256" alt="images1" src="https://github.com/user-attachments/assets/4728e3ac-c217-433d-a32d-f87c305cda49" />
<img width="739" height="415" alt="images2" src="https://github.com/user-attachments/assets/0b9df06a-3fc6-4a53-9799-d5c36faf13a8" />

<img width="701" height="438" alt="images3" src="https://github.com/user-attachments/assets/fab92403-e8e7-4e77-8e7c-c53e61908b5c" />
<img width="543" height="368" alt="images4" src="https://github.com/user-attachments/assets/ece69b1d-4340-4d75-9224-259418ec5154" />

## Release `16.0.3` Verification Checklist

- [x] **Core Engine**: Rebased on **Firefox `153.8.0esr`** (GeckoView `153.8.0esr` on Android) with security backports from Firefox 161 (`#45494`, `#45499`).
- [x] **Tor & NoScript**: Updated **Tor** to `0.4.9.17` and **NoScript** to `13.6.39.1984`, plus Go `1.26.11` and `apt` security fix (`CVE-2026-109518`).
- [x] **Worker & Oracle Hardening**: Patched SharedWorker load redirections (`#45429`), nested `blob:` worker propagation (`#45432`), anti-tampering beyond xray wrappers (`#45472`), and local file event-oracle path bypasses (`#45473`).

Verify bridge configuration lines offline with `src/bridge_lint.rs` (`configs/transports.toml`).

<p align="center">

<img width="1460" height="730" alt="images5" src="https://github.com/user-attachments/assets/328842a0-670a-4f43-9b84-aec69d1aa02b" />
<img width="596" height="335" alt="images6" src="https://github.com/user-attachments/assets/988828e1-b63e-4854-b06d-716c2859e985" />
<img width="702" height="437" alt="images7" src="https://github.com/user-attachments/assets/7d9ad6b9-8825-4a2b-95d5-ffdd72a4ef43" />

</p>
