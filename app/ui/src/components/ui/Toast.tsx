export function ToastItem({ message, type }: { message: string; type: "success" | "error" }) {
  return (
    <div className={`rounded-lg px-4 py-3 text-sm font-medium text-white ${type === "success" ? "bg-green-600" : "bg-red-600"}`}>
      {message}
    </div>
  );
}