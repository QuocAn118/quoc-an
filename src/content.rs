//! Page copy and links, kept in one place.

pub const A: &str = "/sites/united-carriers";
/// Asset URL under `public/sites/united-carriers`.
pub fn asset(path: &str) -> String {
    format!("{A}/{path}")
}

/// Link target for a site route. Contact and services live on this page; the rest are local routes.
/// shortcut: subpages (/about, /insights/...) are not built yet and 404, add them before launch.
pub fn src(path: &str) -> String {
    match path {
        "/contact" => "#contact".into(),
        "/services" => "#services".into(),
        _ => path.into(),
    }
}

/// Placeholder contact details: replace with the real ones before launch.
pub const EMAIL: &str = "contact@quocan.vn";
pub const HOTLINE: &str = "+84 28 0000 0000";

pub struct Link {
    pub label: &'static str,
    pub href: &'static str,
}

pub struct News {
    pub title: &'static str,
    pub href: &'static str,
}

pub const NEWS: [News; 3] = [
    News { title: "Cyclone Arnab Disrupts India's Transport Network as Severe Weather Threatens Ports, Airports and Rail Services", href: "/insights/cyclone-arnab-disrupts-indias-transport-network-as-severe-weather-threatens-ports-airports-and-rail-services" },
    News { title: "Government extends RELIEF scheme as low-margin exports struggle amid West Asia crisis", href: "/insights/government-extends-relief-scheme-as-low-margin-exports-struggle-amid-west-asia-crisis" },
    News { title: "Typhoon Champi: Ningbo Port Prepares for Potential Container Shipping Disruptions", href: "/insights/typhoon-champi-ningbo-port-prepares-for-potential-container-shipping-disruptions" },
];

pub const NAV: [Link; 6] = [
    Link { label: "About", href: "/about" },
    Link { label: "Services", href: "/services" },
    Link { label: "Industries", href: "/industries" },
    Link { label: "Insights", href: "/insights" },
    Link { label: "Careers", href: "/careers" },
    Link { label: "Contact", href: "/contact" },
];

pub struct Stat {
    pub value: f64,
    pub decimals: usize,
    pub thousands: bool,
    pub suffix: &'static str,
    pub label: &'static str,
}

pub const STATS: [Stat; 3] = [
    Stat { value: 2500.0, decimals: 0, thousands: true, suffix: "+", label: "Shipments per month" },
    Stat { value: 98.2, decimals: 1, thousands: false, suffix: "%", label: "On-time delivery rate" },
    Stat { value: 8.0, decimals: 0, thousands: false, suffix: "+", label: "Years in operation" },
];

pub struct Item {
    pub title: &'static str,
    pub icon: &'static str,
    pub desc: &'static str,
}

pub const SERVICES: [Item; 6] = [
    Item { title: "Air freight", icon: "air-freight.png", desc: "Express, priority, and deferred options across global trade lanes — managed end to end for speed and schedule integrity." },
    Item { title: "Ocean Freight", icon: "sea-freight.png", desc: "FCL, LCL, and specialised cargo movements, with structured carrier selection and routing for cost and reliability." },
    Item { title: "Customs Brokerage", icon: "custom-brokerage.png", desc: "In-house licensed brokerage covering classification, compliance, and quarantine — full control, no outsourcing." },
    Item { title: "Warehousing and 3PL", icon: "warehousing-and-3pl.png", desc: "Scalable storage, pick and pack, and distribution — fully integrated with freight and transport operations." },
    Item { title: "Project Cargo", icon: "project-cargo.png", desc: "Specialist handling for oversized and complex shipments — from permits to engineered load configurations." },
    Item { title: "Domestic & Interstate Transport", icon: "domestic-interstate-transport.png", desc: "Local, metro, and interstate transport managed for consistent service levels and full delivery visibility." },
];

pub const FEATURES: [Item; 3] = [
    Item { title: "Real-Time Freight Tracking", icon: "feature-icon-2.png", desc: "Know exactly where your cargo is at every milestone. Live visibility means faster decisions and zero guesswork." },
    Item { title: "Global Network Coverage", icon: "feature-icon-1.png", desc: "From APAC lanes to international corridors, our partner network spans every major trade route your business relies on." },
    Item { title: "24/7 Customer Support", icon: "feature-icon.png", desc: "Real people, always available. Whether it is a routine update or an urgent issue, we pick up the phone and we own the outcome." },
];

pub const WHY: [Item; 5] = [
    Item { title: "One Point of Contact", icon: "wu-1.png", desc: "No more chasing multiple vendors. One team manages your entire shipment from origin to destination." },
    Item { title: "Full Supply Chain Visibility", icon: "wu-2.png", desc: "Track your freight in real time and get proactive updates before issues become delays." },
    Item { title: "Compliance You Can Trust", icon: "wu-3.png", desc: "Our licensed customs brokers keep your shipments moving within every regulatory requirement across APAC." },
    Item { title: "Competitive, Transparent Pricing", icon: "wu-4.png", desc: "No hidden fees. Clear, competitive pricing backed by responsive sales support throughout the shipment." },
    Item { title: "Fast Issue Resolution", icon: "wu-5.png", desc: "When something unexpected happens, we do not point fingers — we solve it. Our team acts immediately to protect your timeline." },
];

pub struct Testimonial {
    pub name: &'static str,
    pub role: &'static str,
    pub company: &'static str,
    /// Paragraphs.
    pub quote: &'static [&'static str],
}

impl Testimonial {
    /// "Linh Tran" -> "LT", shown in place of a photo.
    pub fn initials(&self) -> String {
        self.name.split_whitespace().filter_map(|w| w.chars().next()).collect()
    }
}

// Sample quotes from fictional customers: replace with real, approved testimonials.
pub const TESTIMONIALS: [Testimonial; 3] = [
    Testimonial {
        name: "Linh Tran",
        role: "Operations Director",
        company: "Saigon Home Goods",
        quote: &[
            "Quoc An runs our inbound freight from China and Korea end to end. One account manager knows our business, answers the phone, and fixes problems before we even hear about them.",
            "We stopped juggling five vendors the month we switched.",
        ],
    },
    Testimonial {
        name: "Daniel Koh",
        role: "Regional Supply Chain Manager, Consumer Electronics",
        company: "Northwind Devices",
        quote: &["Our first project shipment into Vietnam had tight customs windows and oversized cargo. The Quoc An team mapped every permit and handoff in advance, tracked the cargo daily, and delivered dock to dock without a single surprise. That kind of attention is rare in this industry."],
    },
    Testimonial {
        name: "Mai Nguyen",
        role: "Head of Procurement",
        company: "Lotus Apparel",
        quote: &["We moved our garment exports to Quoc An two seasons ago. They shortened our lead time to Europe, negotiated better ocean rates on our behalf, and kept compliance paperwork clean across every lane. For a fashion business where timing is everything, they have become part of our team."],
    },
];

pub struct Insight {
    pub date: &'static str,
    pub region: &'static str,
    pub img: &'static str,
    pub title: &'static str,
    pub href: &'static str,
}

pub const INSIGHTS: [Insight; 6] = [
    Insight { date: "October 28, 2026", region: "Asia", img: "281026.webp", title: NEWS[0].title, href: NEWS[0].href },
    Insight { date: "October 27, 2026", region: "Middle East & Africa", img: "271026.jpg", title: NEWS[1].title, href: NEWS[1].href },
    Insight { date: "October 20, 2026", region: "Asia Pacific", img: "champi.jpeg", title: NEWS[2].title, href: NEWS[2].href },
    Insight { date: "September 24, 2026", region: "Asia Pacific", img: "240926.jpg", title: "China–Australia Ocean Freight: Rates Are Moving Higher — What Importers Should Watch", href: "/insights/china-australia-ocean-freight-rates-are-moving-higher----what-importers-should-watch" },
    Insight { date: "September 15, 2026", region: "Featured", img: "intro-thumb.jpg", title: "Quoc An Opens a Dedicated Cross-Border Trucking Lane Between Hanoi and Southern China", href: "/insights/quoc-an-cross-border-trucking-lane-hanoi-southern-china" },
    Insight { date: "September 8, 2026", region: "Asia Pacific", img: "china-short-cut.jpg", title: "China Set to Open Pinglu Canal – Its New Shortcut to South-East Asia", href: "/insights/china-set-to-open-pinglu-canal---its-new-shortcut-to-south-east-asia" },
];

pub const FOOTER_COMPANY: [Link; 9] = [
    Link { label: "Home", href: "/" }, Link { label: "Insights", href: "/insights" }, Link { label: "Industries", href: "/industries" },
    Link { label: "About us", href: "/about" }, Link { label: "Merchandise", href: "/merchandises" }, Link { label: "Services", href: "/services" },
    Link { label: "Careers", href: "/careers" }, Link { label: "Community", href: "/community" }, Link { label: "Contact us", href: "/contact" },
];

pub const FOOTER_INDUSTRIES: [&str; 12] = [
    "Fashion & Footwear", "Medical & Healthcare", "Retail", "Technology & Electronics", "Energy & Renewables", "Automotive & Industrial Equipment",
    "Mining & Resources", "Building & Construction", "Project Cargo", "Engineering & Manufacturing", "Food & Beverage", "Agriculture & Commodities",
];

pub const FOOTER_SERVICES: [&str; 12] = [
    "Air Freight", "Ocean Freight", "Customs Brokerage", "Warehousing & 3PL", "Project Cargo", "Domestic & Linehaul Transport",
    "Freight Consolidation Programs", "Cross-Docking & Bypass", "Trade Compliance Advisory", "Supply Chain Optimization", "Quarterly Business Reviews", "Freight & Marine Insurance",
];

pub const OFFICES: [Link; 4] = [
    Link { label: "Vietnam", href: "https://maps.google.com/?q=Ho+Chi+Minh+City" },
    Link { label: "Singapore", href: "https://maps.google.com/?q=Singapore" },
    Link { label: "Hong Kong", href: "https://maps.google.com/?q=Hong+Kong" },
    Link { label: "China", href: "https://maps.google.com/?q=Shenzhen" },
];

pub const LEGAL: [Link; 6] = [
    Link { label: "QHSE", href: "/qhse" }, Link { label: "Privacy Policy", href: "/privacy-policy" }, Link { label: "Terms & Conditions", href: "/terms-conditions" },
    Link { label: "Payment Policy", href: "/payment-policy" }, Link { label: "Delivery Policy", href: "/delivery-shipping-policy" }, Link { label: "Refund & Returns Policy", href: "/refund-returns-policy" },
];

/// (label, icon, href). shortcut: no social accounts yet, links go nowhere until they exist.
pub const SOCIALS: [(&str, &str, &str); 3] = [
    ("LinkedIn", "social-linkedin.svg", "#"),
    ("Instagram", "social-instagram.svg", "#"),
    ("Facebook", "social-facebook.svg", "#"),
];

pub const PAYMENTS: [&str; 9] = ["visa", "mastercard", "discover", "amex", "diners", "jcb", "unionpay", "applepay", "other"];
