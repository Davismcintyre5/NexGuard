import { useEffect } from 'react';
import { useLocation } from 'react-router-dom';
import Hero from '../../components/sections/Hero';
import Features from '../../components/sections/Features';
import Pricing from '../../components/sections/Pricing';
import Testimonials from '../../components/sections/Testimonials';
import FAQ from '../../components/sections/FAQ';
import CTA from '../../components/sections/CTA';

export default function Landing() {
  const { hash } = useLocation();

  useEffect(() => {
    if (!hash) return;
    const section = document.getElementById(hash.slice(1));
    section?.scrollIntoView({ block: 'start' });
  }, [hash]);

  return <><Hero /><Features /><Pricing /><Testimonials /><FAQ /><CTA /></>;
}
