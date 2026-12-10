import { Link } from 'react-router-dom';
import Hero from '../../components/sections/Hero';
import Features from '../../components/sections/Features';
import Pricing from '../../components/sections/Pricing';
import Testimonials from '../../components/sections/Testimonials';
import FAQ from '../../components/sections/FAQ';
import CTA from '../../components/sections/CTA';

export default function Landing() {
  return <><Hero /><Features /><Pricing /><Testimonials /><FAQ /><CTA /></>;
}
