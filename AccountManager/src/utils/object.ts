/** Trả về bản sao object đã xóa 1 key (dùng cho React state Record). */
export function omitKey<K extends string | number, V>(
  record: Record<K, V>,
  key: K
): Record<K, V> {
  if (!(key in record)) return record;
  const next = { ...record };
  delete next[key];
  return next;
}
