import { Cursor, SmoothScroll } from "./Chrome";
import { Header } from "./Header";
import { Hero, Intro } from "./HeroIntro";
import { Cta, Faq, Footer, Insights, Partners } from "./Lower";
import { Services } from "./Services";
import { Testimonials, Why } from "./WhyTestimonials";
import "./united-carriers.css";

export function UnitedCarriersHome() {
  return (
    <div className="uc-page">
      <SmoothScroll />
      <Header />
      <main>
        <Hero />
        <Intro />
        <Services />
        <Why />
        <Testimonials />
        <Partners />
        <Insights />
        <Faq />
        <Cta />
      </main>
      <Footer />
      <Cursor />
    </div>
  );
}
