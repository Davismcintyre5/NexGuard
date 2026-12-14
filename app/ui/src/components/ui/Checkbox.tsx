import { InputHTMLAttributes, forwardRef } from "react";
import { twMerge } from "tailwind-merge";
import clsx from "clsx";

interface CheckboxProps extends InputHTMLAttributes<HTMLInputElement> {
  label?: string;
}

export const Checkbox = forwardRef<HTMLInputElement, CheckboxProps>(
  ({ className, label, ...props }, ref) => {
    return (
      <label className="flex items-center gap-2 cursor-pointer">
        <input
          type="checkbox"
          ref={ref}
          className={twMerge(
            clsx(
              "h-4 w-4 rounded border-dark-700 bg-dark-800 text-brand-500 focus:ring-brand-500 focus:ring-offset-dark-900",
              className
            )
          )}
          {...props}
        />
        {label && <span className="text-sm text-slate-300">{label}</span>}
      </label>
    );
  }
);
Checkbox.displayName = "Checkbox";