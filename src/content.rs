//! Page copy and links, kept in one place.

pub const A: &str = "/sites/united-carriers";
const SRC: &str = "https://unitedcarriers.com";

/// Asset URL under `public/sites/united-carriers`.
pub fn asset(path: &str) -> String {
    format!("{A}/{path}")
}

/// Out-of-scope routes stay on the source site.
pub fn src(path: &str) -> String {
    if ["http", "mailto:", "tel:"].iter().any(|p| path.starts_with(p)) {
        path.to_string()
    } else {
        format!("{SRC}{path}")
    }
}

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
    Item { title: "Global Network overage", icon: "feature-icon-1.png", desc: "From APAC lanes to international corridors, our partner network spans every major trade route your business relies on." },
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
    pub img: &'static str,
    /// Paragraphs.
    pub quote: &'static [&'static str],
}

pub const TESTIMONIALS: [Testimonial; 3] = [
    Testimonial {
        name: "Thomas Munro",
        role: "Director",
        company: "Picha Group",
        img: "thomas-munro.webp",
        quote: &[
            "My business wouldn't function without this team. Extremely talented with immense experience tailoring each consignment based on its merits. We have our dedicated account managers that know our business, are responsive and provide personalised serviced which we never had with bigger companies.",
            "UC for the win.",
        ],
    },
    Testimonial {
        name: "Francis Fung",
        role: "APAC Supply Chain Operations Director, US Fortune 500 Telecom and Communications Supplier",
        company: "Commscope",
        img: "francis-fung.webp",
        quote: &["As a first time supplier shipping equipment to support one of the major Australian infrastructure project I came up against uncharted territories. It was a three months discovery and mobilization period until the first shipment left its origin airborne for Melbourne. Looking back I really appreciate Chris effort in helping a potential customer to understand what are required and how to go about the execution. Our first time right delivery to my Customer's 3PL was no coincident. It was Chris' relentless attention to details and pro-active monitoring of the process that ensured a smooth dock to dock delivery. I would like to offer Chris my most sincere congratulation in his new venture with United Carriers."],
    },
    Testimonial {
        name: "Alex Hughes",
        role: "Senior Management",
        company: "Factory X",
        img: "alex-hughes.webp",
        quote: &["I worked closely with Chris over several years to build a seamless, cost effective supply chain for one of Australia's s largest fashion retail companies. Chris' knowledge and passion for the industry was apparent from day one. As anyone who works in logistics understands, your freight parter is more than just a service provider, they are an integral part of your business. Chris was not only able to help us streamline our operations throughout Asia and shorten our time to market, but through his willingness to negotiate great rates on our behalf, also provide significant cost savings. For anyone looking for a freight agent who is always available and ready to assist in anyway possible, then I cannot recommend Chris Lebon and United Carriers any higher."],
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
    Insight { date: "September 15, 2026", region: "Featured", img: "2026_wmel_lba.jpeg", title: "United Carriers & Christopher Lebon Named 2026 Local Business Awards Finalists", href: "/insights/insights-united-carriers-christopher-lebon-2026-local-business-awards-finalists" },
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
    Link { label: "Australia", href: "https://maps.app.goo.gl/Wo3HTZ3bHKgvpLSf6" },
    Link { label: "New Zealand", href: "https://maps.app.goo.gl/MY72RWDvzi98ctQH8" },
    Link { label: "Hong Kong", href: "https://maps.app.goo.gl/dVjZ1Tj1mA3hvyz57" },
    Link { label: "China", href: "https://maps.app.goo.gl/LGkpAa58xsu5PNyE8" },
];

pub const LEGAL: [Link; 6] = [
    Link { label: "QHSE", href: "/qhse" }, Link { label: "Privacy Policy", href: "/privacy-policy" }, Link { label: "Terms & Conditions", href: "/terms-conditions" },
    Link { label: "Payment Policy", href: "/payment-policy" }, Link { label: "Delivery Policy", href: "/delivery-shipping-policy" }, Link { label: "Refund & Returns Policy", href: "/refund-returns-policy" },
];

/// (label, icon, href)
pub const SOCIALS: [(&str, &str, &str); 3] = [
    ("LinkedIn", "social-linkedin.svg", "https://www.linkedin.com/company/united-carriers-apac/"),
    ("Instagram", "social-instagram.svg", "https://www.instagram.com/unitedcarriersofficial"),
    ("Facebook", "social-facebook.svg", "https://www.facebook.com/UnitedCarriersOfficial"),
];

pub const PAYMENTS: [&str; 9] = ["visa", "mastercard", "discover", "amex", "diners", "jcb", "unionpay", "applepay", "other"];
