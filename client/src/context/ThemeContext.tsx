import { createContext, useContext, useEffect, useState, ReactNode } from 'react';
import { getStorage, setStorage } from '../utils/storage';

const ThemeContext = createContext({ dark: true, toggle: () => {} });

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [dark, setDark] = useState(() => getStorage('nexguard.theme', true));
  useEffect(() => {
    setStorage('nexguard.theme', dark);
    document.documentElement.classList.toggle('dark', dark);
  }, [dark]);
  return <ThemeContext.Provider value={{ dark, toggle: () => setDark((value) => !value) }}>{children}</ThemeContext.Provider>;
}

export const useTheme = () => useContext(ThemeContext);
