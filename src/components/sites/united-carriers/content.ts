export const A = "/sites/united-carriers";
export const SRC = "https://unitedcarriers.com";

/** Out-of-scope routes stay on the source site. */
export const src = (path: string) => (path.startsWith("http") || path.startsWith("mailto:") || path.startsWith("tel:") ? path : SRC + path);

export const news = [
  { title: "Cyclone Arnab Disrupts India's Transport Network as Severe Weather Threatens Ports, Airports and Rail Services", href: "/insights/cyclone-arnab-disrupts-indias-transport-network-as-severe-weather-threatens-ports-airports-and-rail-services" },
  { title: "Government extends RELIEF scheme as low-margin exports struggle amid West Asia crisis", href: "/insights/government-extends-relief-scheme-as-low-margin-exports-struggle-amid-west-asia-crisis" },
  { title: "Typhoon Champi: Ningbo Port Prepares for Potential Container Shipping Disruptions", href: "/insights/typhoon-champi-ningbo-port-prepares-for-potential-container-shipping-disruptions" },
];

export const navLinks = [
  { label: "About", href: "/about" },
  { label: "Services", href: "/services" },
  { label: "Industries", href: "/industries" },
  { label: "Insights", href: "/insights" },
  { label: "Careers", href: "/careers" },
  { label: "Contact", href: "/contact" },
];

export const dropdownLinks = [{ label: "Home", href: "/" }, ...navLinks.slice(0, 5), { label: "Community", href: "/community" }, navLinks[5]];

export const stats = [
  { value: 2500, decimals: 0, thousands: true, suffix: "+", label: "Shipments per month" },
  { value: 98.2, decimals: 1, thousands: false, suffix: "%", label: "On-time delivery rate" },
  { value: 8, decimals: 0, thousands: false, suffix: "+", label: "Years in operation" },
];

export const services = [
  { title: "Air freight", icon: "air-freight.png", desc: "Express, priority, and deferred options across global trade lanes — managed end to end for speed and schedule integrity." },
  { title: "Ocean Freight", icon: "sea-freight.png", desc: "FCL, LCL, and specialised cargo movements, with structured carrier selection and routing for cost and reliability." },
  { title: "Customs Brokerage", icon: "custom-brokerage.png", desc: "In-house licensed brokerage covering classification, compliance, and quarantine — full control, no outsourcing." },
  { title: "Warehousing and 3PL", icon: "warehousing-and-3pl.png", desc: "Scalable storage, pick and pack, and distribution — fully integrated with freight and transport operations." },
  { title: "Project Cargo", icon: "project-cargo.png", desc: "Specialist handling for oversized and complex shipments — from permits to engineered load configurations." },
  { title: "Domestic & Interstate Transport", icon: "domestic-interstate-transport.png", desc: "Local, metro, and interstate transport managed for consistent service levels and full delivery visibility." },
];

export const features = [
  { title: "Real-Time Freight Tracking", icon: "feature-icon-2.png", desc: "Know exactly where your cargo is at every milestone. Live visibility means faster decisions and zero guesswork." },
  { title: "Global Network overage", icon: "feature-icon-1.png", desc: "From APAC lanes to international corridors, our partner network spans every major trade route your business relies on." },
  { title: "24/7 Customer Support", icon: "feature-icon.png", desc: "Real people, always available. Whether it is a routine update or an urgent issue, we pick up the phone and we own the outcome." },
];

export const whyItems = [
  { title: "One Point of Contact", icon: "wu-1.png", desc: "No more chasing multiple vendors. One team manages your entire shipment from origin to destination." },
  { title: "Full Supply Chain Visibility", icon: "wu-2.png", desc: "Track your freight in real time and get proactive updates before issues become delays." },
  { title: "Compliance You Can Trust", icon: "wu-3.png", desc: "Our licensed customs brokers keep your shipments moving within every regulatory requirement across APAC." },
  { title: "Competitive, Transparent Pricing", icon: "wu-4.png", desc: "No hidden fees. Clear, competitive pricing backed by responsive sales support throughout the shipment." },
  { title: "Fast Issue Resolution", icon: "wu-5.png", desc: "When something unexpected happens, we do not point fingers — we solve it. Our team acts immediately to protect your timeline." },
];

export const testimonials = [
  {
    name: "Thomas Munro",
    role: "Director",
    company: "Picha Group",
    img: "thomas-munro.webp",
    quote: "My business wouldn't function without this team. Extremely talented with immense experience tailoring each consignment based on its merits. We have our dedicated account managers that know our business, are responsive and provide personalised serviced which we never had with bigger companies.\nUC for the win.",
  },
  {
    name: "Francis Fung",
    role: "APAC Supply Chain Operations Director, US Fortune 500 Telecom and Communications Supplier",
    company: "Commscope",
    img: "francis-fung.webp",
    quote: "As a first time supplier shipping equipment to support one of the major Australian infrastructure project I came up against uncharted territories. It was a three months discovery and mobilization period until the first shipment left its origin airborne for Melbourne. Looking back I really appreciate Chris effort in helping a potential customer to understand what are required and how to go about the execution. Our first time right delivery to my Customer's 3PL was no coincident. It was Chris' relentless attention to details and pro-active monitoring of the process that ensured a smooth dock to dock delivery. I would like to offer Chris my most sincere congratulation in his new venture with United Carriers.",
  },
  {
    name: "Alex Hughes",
    role: "Senior Management",
    company: "Factory X",
    img: "alex-hughes.webp",
    quote: "I worked closely with Chris over several years to build a seamless, cost effective supply chain for one of Australia's s largest fashion retail companies. Chris' knowledge and passion for the industry was apparent from day one. As anyone who works in logistics understands, your freight parter is more than just a service provider, they are an integral part of your business. Chris was not only able to help us streamline our operations throughout Asia and shorten our time to market, but through his willingness to negotiate great rates on our behalf, also provide significant cost savings. For anyone looking for a freight agent who is always available and ready to assist in anyway possible, then I cannot recommend Chris Lebon and United Carriers any higher.",
  },
];

// [alt, default logo (N → state-default-logo-N.png, or a filename), hover image]. The source ships no default image for logo 12.
export const partnerGroups = [
  {
    label: "airlines",
    logos: [
      ["Air china", "20", "state-hover-logo-20.png"], ["Vietnam Airlines", "23", "state-hover-logo-23.png"], ["British airways", "33", "state-hover-logo-33.png"],
      ["FUJI Airways", "32", "state-hover-logo-32.png"], ["Malaysia", "31", "state-hover-logo-31.png"], ["China Southern", "30", "state-hover-logo-30.png"],
      ["Qatar airways", "29", "state-hover-logo-29.png"], ["China eastern", "28", "state-hover-logo-28.png"], ["Qantas", "27", "state-hover-logo-27.png"],
      ["Air new zealand", "26", "state-default-logo-26.png"], ["Etihad", "25", "state-hover-logo-25.png"], ["Cathay", "24", "state-hover-logo-24.png"],
      ["Singapore airlines", "22", "state-hover-logo-22.png"], ["UNITED", "21", "state-hover-logo-21.png"], ["Emirates", "19", "logo-1-1-.png"],
      ["AIR INDIA", "18", "state-hover-logo-18.png"], ["Thai", "16", "state-hover-logo-16.png"],
    ],
  },
  {
    label: "shipping lines",
    logos: [
      ["OCOL", "17", "state-hover-logo-17.png"], ["Hamburg", "15", "state-hover-logo-15.png"], ["ZIM", "14", "state-hover-logo-14.png"],
      ["CMA CGM", "13", "state-hover-logo-13.png"], ["Wallenius wilhelmsen", "state-hover-logo-12.png", "state-hover-logo-12.png"], ["Sinotrans", "11", "state-hover-logo-11.png"],
      ["NYK line", "10", "state-hover-logo-10.png"], ["K-line", "9", "state-hover-logo-9.png"], ["COSCO", "8", "state-hover-logo-8.png"],
      ["Evergreen line", "7", "state-hover-logo-7.png"], ["YANG MING", "6", "state-hover-logo-6.png"], ["PIL", "5", "state-hover-logo-5.png"],
      ["MSC", "4", "state-hover-logo-4.png"], ["HMM", "3", "state-hover-logo-3.png"], ["MAERSK", "2", "logo-3-1-.png"], ["APL", "1", "state-hover-logo-1.png"],
    ],
  },
] as const;

export const insights = [
  { date: "October 28, 2026", region: "Asia", img: "281026.webp", title: "Cyclone Arnab Disrupts India's Transport Network as Severe Weather Threatens Ports, Airports and Rail Services", href: news[0].href },
  { date: "October 27, 2026", region: "Middle East & Africa", img: "271026.jpg", title: "Government extends RELIEF scheme as low-margin exports struggle amid West Asia crisis", href: news[1].href },
  { date: "October 20, 2026", region: "Asia Pacific", img: "champi.jpeg", title: "Typhoon Champi: Ningbo Port Prepares for Potential Container Shipping Disruptions", href: news[2].href },
  { date: "September 24, 2026", region: "Asia Pacific", img: "240926.jpg", title: "China–Australia Ocean Freight: Rates Are Moving Higher — What Importers Should Watch", href: "/insights/china-australia-ocean-freight-rates-are-moving-higher----what-importers-should-watch" },
  { date: "September 15, 2026", region: "Featured", img: "2026_wmel_lba.jpeg", title: "United Carriers & Christopher Lebon Named 2026 Local Business Awards Finalists", href: "/insights/insights-united-carriers-christopher-lebon-2026-local-business-awards-finalists" },
  { date: "September 8, 2026", region: "Asia Pacific", img: "china-short-cut.jpg", title: "China Set to Open Pinglu Canal – Its New Shortcut to South-East Asia", href: "/insights/china-set-to-open-pinglu-canal---its-new-shortcut-to-south-east-asia" },
];

export const faqs = [
  ["What does United Carriers do?", "United Carriers is a global freight forwarding and logistics provider delivering end-to-end supply chain solutions, including airfreight, seafreight, customs brokerage, warehousing, and transport."],
  ["What industries do you specialise in?", "We support a broad range of industries including retail, fashion, food & beverage, industrial, project cargo, and technology."],
  ["What shipping methods do you offer?", "We offer airfreight, seafreight (FCL & LCL), breakbulk, RO/RO, and multimodal transport solutions."],
  ["Do you provide customs clearance services?", "Yes, we offer in-house customs brokerage to manage import and export clearances efficiently."],
  ["How is freight pricing calculated?", "Pricing depends on factors such as shipment size, weight, origin, destination, mode of transport, and current market conditions."],
  ["Do you offer warehousing and 3PL services?", "Yes, we provide storage, pick and pack, inventory management, and distribution solutions."],
  ["Can you handle oversized or heavy cargo?", "Yes, we specialise in project cargo including out-of-gauge (OOG) and heavy lift shipments."],
  ["How do I request a quote?", "You can contact us via our website, email, or phone with your shipment details."],
] as const;

export const footerCompany = [
  { label: "Home", href: "/" }, { label: "Insights", href: "/insights" }, { label: "Industries", href: "/industries" },
  { label: "About us", href: "/about" }, { label: "Merchandise", href: "/merchandises" }, { label: "Services", href: "/services" },
  { label: "Careers", href: "/careers" }, { label: "Community", href: "/community" }, { label: "Contact us", href: "/contact" },
];

export const footerIndustries = [
  "Fashion & Footwear", "Medical & Healthcare", "Retail", "Technology & Electronics", "Energy & Renewables", "Automotive & Industrial Equipment",
  "Mining & Resources", "Building & Construction", "Project Cargo", "Engineering & Manufacturing", "Food & Beverage", "Agriculture & Commodities",
];

export const footerServices = [
  "Air Freight", "Ocean Freight", "Customs Brokerage", "Warehousing & 3PL", "Project Cargo", "Domestic & Linehaul Transport",
  "Freight Consolidation Programs", "Cross-Docking & Bypass", "Trade Compliance Advisory", "Supply Chain Optimization", "Quarterly Business Reviews", "Freight & Marine Insurance",
];

export const offices = [
  { label: "Australia", href: "https://maps.app.goo.gl/Wo3HTZ3bHKgvpLSf6" },
  { label: "New Zealand", href: "https://maps.app.goo.gl/MY72RWDvzi98ctQH8" },
  { label: "Hong Kong", href: "https://maps.app.goo.gl/dVjZ1Tj1mA3hvyz57" },
  { label: "China", href: "https://maps.app.goo.gl/LGkpAa58xsu5PNyE8" },
];

export const legal = [
  { label: "QHSE", href: "/qhse" }, { label: "Privacy Policy", href: "/privacy-policy" }, { label: "Terms & Conditions", href: "/terms-conditions" },
  { label: "Payment Policy", href: "/payment-policy" }, { label: "Delivery Policy", href: "/delivery-shipping-policy" }, { label: "Refund & Returns Policy", href: "/refund-returns-policy" },
];

export const socials = [
  { label: "LinkedIn", icon: "social-linkedin.svg", href: "https://www.linkedin.com/company/united-carriers-apac/" },
  { label: "Instagram", icon: "social-instagram.svg", href: "https://www.instagram.com/unitedcarriersofficial" },
  { label: "Facebook", icon: "social-facebook.svg", href: "https://www.facebook.com/UnitedCarriersOfficial" },
];

export const payments = ["visa", "mastercard", "discover", "amex", "diners", "jcb", "unionpay", "applepay", "other"];
