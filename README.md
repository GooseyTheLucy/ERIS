# ERIS

**Embedded Runtime Installation Software**

*Uninvited. Still here.*

[Wiki](https://gitlab.com/lu.cy/eris/-/wikis/home)
 | [Contributing](CONTRIBUTING.md)
 | [License](LICENSE)
 | [Ko-fi](https://ko-fi.com/gooseythelucy)

ERIS is a jailbreak for Hyundai Motor Group’s Linux Gen5W Standard-class infotainment systems (`S5W_L`) with the original (legacy) updater. It works on cars such as the [Hyundai IONIQ 5](https://gen5w-check.jailbreak.guide/ioniq5) and [Kia EV6](https://gen5w-check.jailbreak.guide/ev6) in European, Australian, and other `S5W_L` markets.

[Check your vehicle and region in Gen5W Quick Check](https://gen5w-check.jailbreak.guide/).

> [!warning] Use ERIS at your own risk
> Modifying your vehicle's software can be incredibly risky.
> By using ERIS, its affiliated projects, or software installed through it, you accept full responsibility for any detrimental effects arising from its use, including, but not limited to:
> - loss of warranty coverage
> - a bricked head unit
> - thermonuclear war
> - dead USB flash drives; or
> - getting fired after your in-vehicle infotainment system guides you into a pond.
>
> Modifying your vehicle in this way may be illegal in your jurisdiction.
> It is your responsibility to ensure you comply with all applicable laws and regulations.
>
> While great care is taken to reduce the risk of Bad Things happening, ERIS is provided as-is and without warranty.

> [!important] ERIS is free software
> If you paid for ERIS, or paid someone to install it for you, you were scammed. Ask for your money back.
>
> ERIS has no paid edition, activation fee, authorised reseller, or approved installation service. Installation is intentionally simple and fully documented in the [ERIS Wiki](https://gitlab.com/lu.cy/eris/-/wikis/home).

> [!tip] Exploit Credit
> Huge thank you to Hurtigfyr/CloudPapi for finding and releasing [usb2root](https://github.com/CloudPapi/gen5w-s5w_l-usb2root), the exploit ERIS is built on.

[[_TOC_]]

## Support ERIS

ERIS is developed independently and made available free of charge. Researching the platform, writing and reviewing code, maintaining documentation, preparing release packages, and testing changes on real hardware all take considerable time, effort, storage space, and the costs associated with that.

Donations help me continue this work across ERIS and related Gen5W projects, including further compatibility testing and documentation, and help cover the costs of storage, USB media, test equipment, vehicle access, and the time spent developing ERIS and my related Gen5W projects.

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/gooseythelucy)

Donations are entirely optional and do not purchase support, development priority, features, or any guarantee of compatibility.

## Compatibility

ERIS is compatible with Standard-class Gen5W (`S5W_L`) vehicles using the legacy updater path, such as the Hyundai IONIQ 5, Kia EV6, and more. You can check which updater path your vehicle uses with [Gen5W Quick Check](https://gen5w-check.jailbreak.guide/).

### ERIS compatibility quick reference

| Vehicle | Market | Installed software | Result |
|---|---|---|---|
| 2022 - 2024 Hyundai IONIQ 5 | Europe | `260128` | Confirmed |
| 2020 Hyundai i30 N | Europe | `260820` | Confirmed |
| 2022 Hyundai i30 Sedan N | Australia | `260820` | Confirmed |
| 2019 - 2023 Hyundai Kona Electric | Europe | `260820` | Confirmed |
| 2023 Hyundai Tucson HEV | Europe | `260820` | Confirmed |
| 2020 Kia Niro EV | Europe | `260128` | Confirmed |
| 2021 Kia Ceed | Europe | `260820` | Confirmed |
| 2022 - 2023 Kia EV6 | Europe | `260128` | Confirmed |
| 2022 - 2024 Kia EV6 (including GT) | Europe | `260820` | Confirmed |
| 2023 Kia Niro | Europe | `260128` | Confirmed |
| 2021 Kia Sportage | Europe | `260820` | Confirmed |
| 2023 Kia EV6 | Australia | `251204` | Confirmed |
| 2023 Kia EV6 | Australia | `260820` | Confirmed |
| 2022 Kia Sorento | Europe | `260820` | Confirmed |
| All legacy updater cars | All regions | `260820` | Confirmed in VM |

The [Compatibility wiki page](https://gitlab.com/lu.cy/eris/-/wikis/compatibility) is the full maintained compatibility list and may contain more info than this README.

ERIS currently supports the latest Gen5W software, being version `260820`.

### Is ERIS right for my IONIQ 5 or EV6?

ERIS works on the Hyundai IONIQ 5 and the Kia EV6 in `S5W_L` regions such as Europe and Australia. Select your vehicle and region in [Gen5W Quick Check](https://gen5w-check.jailbreak.guide/) to determine which jailbreak to use.

If your vehicle uses a different software platform or updater path:

- For a UNECE `S5W_L` system, use [SINON](https://gitlab.com/lu.cy/sinon), ERIS' sister project for UNECE cars.
- For an `S5W_M` system, see [NEMESIS](https://github.com/xwtk/hmg_nemesis) or [HMG-API](https://github.com/Open-HMG/HMG-API). These are independent projects: ERIS is not affiliated with and does not endorse them. These links are provided only to direct owners of incompatible vehicles towards potentially relevant alternatives.

## Philosophy

ERIS is intended to be a foundation for Linux-based jailbreaks, not a collection of vehicle modifications. It aims to touch as few files and make as few changes to the root file system as possible.

ERIS' features include:
- placing SMACK into permissive mode so that its access-control policy does not prevent payloads from working (note this isn't strictly needed on legacy cars)
- providing a small USB payload runner for executing user-supplied code as root
- adding a visible entry to the Settings application confirming that ERIS is installed
- providing a boot-time recovery path for emergency recovery
- supporting clean uninstallation
- providing an entry point for installing separate modification packages.

ERIS deliberately does not provide vehicle features such as:
- wireless CarPlay or Android Auto
- phone-projection turn-by-turn directions in the instrument cluster or head-up display
- automatic changes to, or disabling of, vehicle settings
- manual battery preconditioning controls; or
- CarPlay Ultra.

Some of these features may be technically possible on the platform, but they are intentionally outside ERIS's scope, and may eventually be provided by separate projects.

Keeping ERIS small makes it easier to understand, maintain, recover, and remove. Installing ERIS should not silently turn the head unit into something else; it should give its owner a reliable way to decide what runs on it, no matter what that software may be.

## Responsible use

ERIS is intended for lawful use on systems you own or have permission to modify. It does not grant permission to violate applicable laws, interfere with vehicle safety systems, or infringe the rights of others.

The creators of ERIS do not support using ERIS to:
- defeat driver-distraction safeguards for use while a vehicle is in motion
- track, monitor, or collect information about individuals without their express consent and knowledge
- access or modify vehicles, systems, or property without the owner's express consent and knowledge
- deliberately damage property; or
- knowingly endanger vehicle occupants or other road users.

No assistance will be provided for these or similarly unethical use cases. Contributions designed to enable them will be rejected, and people seeking such assistance may be restricted from contributing or otherwise participating in the project.

This responsible-use statement is a project policy. It does not add restrictions to the rights granted under this project's license.

## Usage

A pre-built `VarUpgrade` is available from the [latest ERIS release](https://gitlab.com/lu.cy/eris/-/releases/permalink/latest#release). Download it and follow the [ERIS installation guide](https://gitlab.com/lu.cy/eris/-/wikis/installation). You do not need a key when using the pre-built file.

If you wish to build your own installer, the ERIS builder encrypts the installer into a `VarUpgrade` file using a Hyundai TE2 xcryption key that you supply at build time.

The key is not included in ERIS. You either pass it with `-k`/`--key`, or set the `ERIS_KEY` environment variable:

```sh
eris-builder --key <TE2-xcryption-key>
# or
ERIS_KEY=<TE2-xcryption-key> eris-builder
```

Copy the resulting `VarUpgrade` to the root of a FAT32 or exFAT USB stick, then plug the stick into the head unit. Confirm the `Install ERIS?` popup to install ERIS, the head unit will reboot when installation completes.

The ERIS wiki also explains how to:

- [check compatibility](https://gitlab.com/lu.cy/eris/-/wikis/compatibility)
- [run payloads and use ERIS](https://gitlab.com/lu.cy/eris/-/wikis/using-eris)
- [troubleshoot problems](https://gitlab.com/lu.cy/eris/-/wikis/troubleshooting)
- [uninstall ERIS](https://gitlab.com/lu.cy/eris/-/wikis/uninstallation)
- [report an issue](https://gitlab.com/lu.cy/eris/-/wikis/reporting-issues)

Instructions for building ERIS itself are in [CONTRIBUTING.md](CONTRIBUTING.md).

## AI usage and contribution rules

ERIS is human-led. Its code is reviewed by humans, and the codebase is understood in its entirety. AI-assisted tools have been primarily used for testing and code quality review within ERIS, as a last-resort check to prevent human errors from slipping through (although Rust already helps here).

`AGENTS.md` was drafted with AI assistance and reviewed by a human. I do not know how agent instruction files are supposed to work and have no real interest in learning, but people *will* try to vibe code nonsense for this project. Giving their agents some rules to follow is probably better than leaving them entirely unsupervised.

ERIS is designed to be human-first, readable, and easily understood. The unfortunate reality of the world in `[CURRENT_YEAR]` is that vibe coded slop is inescapable. Therefore, it's not possible nor reasonable to prohibit the use of AI tools in contributions to ERIS.

Instead, any AI use must be disclosed in merge requests, issues, and other submitted contributions. Contributors must understand the code they submit in its entirety.

Every merge request will be reviewed by a human. Reviewers may also use AI-assisted tools as part of that review. Contributions will only be accepted when the code meets the project's quality standards and the contributor demonstrates an understanding of the submitted work.

See [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) for more information.

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or merge request.

## License

ERIS is free and open-source software licensed under the [GNU General Public License version 3 only](LICENSE).

Copyright © 2026 ERIS contributors.

## Disclaimer

ERIS is an independent project and is not affiliated with, authorised by, or endorsed by Hyundai Motor Group, its brands, subsidiaries, suppliers, or affiliates.

All product names and trademarks belong to their respective owners.
