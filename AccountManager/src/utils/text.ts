/** Chuẩn hóa chuỗi tiếng Việt để tìm kiếm không phân biệt hoa/thường & dấu. */
export function normalizeVi(input: string): string {
  return input
    .toLowerCase()
    .replace(/đ/g, "d")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/\s+/g, " ")
    .trim();
}
