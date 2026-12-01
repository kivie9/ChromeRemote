export interface PromptTemplate {
  id: string;
  name: string;
  prompt: string;
  builtin?: boolean;
}

export const BUILTIN_PROMPT_TEMPLATES: ReadonlyArray<PromptTemplate> = [
  {
    id: "builtin_it_cert",
    name: "Ôn thi chứng chỉ IT / AWS / Cloud",
    prompt:
      "Bài viết hỏi kinh nghiệm ôn thi, xin tài liệu, hỏi lộ trình học hoặc phân vân chọn chứng chỉ IT (AWS, Azure, GCP, DevOps, CCNA...). KHÔNG khớp nếu chỉ khoe đỗ chứng chỉ mà không hỏi gì, quảng cáo bán khóa học hoặc tuyển dụng.",
    builtin: true,
  },
  {
    id: "builtin_tutoring",
    name: "Tìm gia sư / lớp ôn thi THPT & Đại học",
    prompt:
      "Bài viết của học sinh hoặc phụ huynh đang tìm gia sư, tìm lớp luyện thi đại học, ôn thi THPT hoặc hỏi tư vấn chọn lớp học. KHÔNG khớp nếu bài viết là người khác đang đi quảng cáo bán khóa học.",
    builtin: true,
  },
  {
    id: "builtin_english",
    name: "Tìm lớp tiếng Anh / IELTS / TOEIC",
    prompt:
      "Bài viết hỏi địa chỉ học tiếng Anh, luyện thi IELTS/TOEIC, xin review trung tâm uy tín hoặc tìm giáo viên dạy kèm. KHÔNG khớp nếu là bài PR, seeding trung tâm hoặc tuyển giáo viên.",
    builtin: true,
  },
  {
    id: "builtin_buyer_intent",
    name: "Khách có nhu cầu mua / tìm dịch vụ",
    prompt:
      "Bài viết của người dùng đang hỏi mua sản phẩm, tìm đơn vị cung cấp dịch vụ uy tín, hỏi báo giá hoặc xin tư vấn lựa chọn. KHÔNG khớp nếu là bài đăng bán hàng, thanh lý hoặc quảng cáo.",
    builtin: true,
  },
  {
    id: "builtin_tech_help",
    name: "Hỏi đáp kỹ thuật / cần hỗ trợ sửa lỗi",
    prompt:
      "Bài viết đặt câu hỏi kỹ thuật, gặp lỗi cần người hướng dẫn xử lý hoặc nhờ tư vấn giải pháp công nghệ. KHÔNG khớp nếu là bài chia sẻ tin tức, meme hoặc tuyển dụng.",
    builtin: true,
  },
  {
    id: "builtin_career",
    name: "Hỏi định hướng nghề nghiệp / tìm việc",
    prompt:
      "Bài viết của ứng viên hoặc sinh viên hỏi định hướng nghề nghiệp, xin review CV, hỏi kinh nghiệm phỏng vấn hoặc tìm cơ hội thực tập/việc làm. KHÔNG khớp nếu là bài đăng tuyển dụng của HR/công ty.",
    builtin: true,
  },
];

export function isPromptTemplateArray(value: unknown): value is PromptTemplate[] {
  return (
    Array.isArray(value) &&
    value.every(
      (item) =>
        typeof item === "object" &&
        item !== null &&
        typeof (item as PromptTemplate).id === "string" &&
        typeof (item as PromptTemplate).name === "string" &&
        typeof (item as PromptTemplate).prompt === "string"
    )
  );
}
