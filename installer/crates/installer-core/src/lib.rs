pub mod acme;
pub mod backup;
pub mod docker;
pub mod models;
pub mod prereqs;
pub mod secrets;
pub mod system;
pub mod tls;
pub mod tools;
pub mod updater;

pub const DEFAULT_REPO_URL: &str = "https://github.com/Vohu-Manah/VohuManah.Core.git";
pub const DEFAULT_GITHUB_REPO_API: &str = "https://api.github.com/repos/Vohu-Manah/VohuManah.Core";
pub const DEFAULT_SQL_SERVER_IMAGE: &str =
    "mcr.microsoft.com/mssql/server:2025-CU9-GDR1-ubuntu-24.04";
pub const DEFAULT_DOCKER_REGISTRY: &str = "ghcr.io/vohu-manah/";
pub const DEFAULT_WEB_API_IMAGE: &str = "vohumanah-web-api";
pub const DEFAULT_WEB_UI_IMAGE: &str = "vohumanah-web-ui";
pub const DEFAULT_SEQ_IMAGE: &str = "datalust/seq:2024.3";
pub const DEFAULT_CADDY_IMAGE: &str = "caddy:2.9-alpine";

pub const DOMAIN_PUBLISH_WARNING_FA: &str =
    "برای انتشار این برنامه روی یک دامنه، به یک سرور مجازی خصوصی (VPS) با آدرس IP عمومی ثابت و تنظیمات حرفه‌ای نیاز دارید. اگر چنین سروری ندارید، قبل از ادامه، آن را تهیه و آماده کنید.";

pub const DOMAIN_PUBLISH_GUIDE_EN: &str = r#"How to publish on a domain
-----------------------------
You need a VPS with a static public IP and professional DNS/
server settings for this step.

1) Register a domain at a registrar (e.g. Namecheap,
   GoDaddy, NIC.ir, ...).
2) Add an A record in your DNS management panel:
   Host/Name : @   (use "www" for a CNAME, see step 4)
   Type      : A
   Value     : <YOUR_VPS_PUBLIC_IP>   (e.g. 185.10.20.30)
   TTL       : 600 (or "Automatic")
3) (Optional) If you have IPv6, also add an AAAA record
   with your public IPv6 address.
4) (Optional) To make www.yourdomain.com work, add a CNAME
   record:
   Host/Name : www
   Type      : CNAME
   Value     : yourdomain.com
5) Wait for DNS propagation (usually a few minutes up to a
   few hours).
6) On your VPS, open TCP ports 80 and 443 in the firewall.
7) Run the SSL certificate step (section 7 of this guide).
8) Bind your domain to the application (see below)."#;
