# PowerProfile v0.2.1 — bản ứng viên kiểm thử Windows

Rust + Win32, tiếng Việt, một tiến trình tray, không service/driver/WebView mới. Dựa trên powermode-tray (MIT OR Apache-2.0); giữ giấy phép trong dự án.

## Cập nhật

Dùng gói ZIP kèm `Update-PowerProfile-v21.ps1` và GitHub CLI đã xác thực. Script chỉ cập nhật source trong repo và dispatch build, không đổi Power Options trên máy. Actions chạy cargo check, cargo test, cargo build và Inno Setup. Tải artifact có tên **PowerProfile-Setup-x64-v0.2.1**; kiểm tra version EXE 0.2.1.0, thoát app cũ rồi cài đè đúng thư mục đang dùng. Không cần gỡ bản cũ. Bộ cài chưa ký số.

## Cơ chế v2.1

- Giữ 169 mục Power Options, AC/DC và 2 màn hình hiện có. Các thiết lập Windows không áp dụng cho thiết bị vẫn có thể không có tác dụng. Không tự sửa những giá trị không thuộc cấu hình đã lưu.
- Lần đầu áp dụng thủ công, sao chép Balanced gốc thành các plan riêng cho những profile đã có giá trị; lưu GUID của plan riêng vào JSON. Không xóa hoặc ghi lại Balanced gốc khi chuyển profile. Plan được lưu và chỉnh trong Control Panel; lúc chuyển chỉ kích hoạt plan, không ghi lại các thông số base. Khi chọn profile để chỉnh trong app, các trường đã lưu đọc lại từ plan tương ứng. Nút Lưu profile ghi vào plan đang chỉnh (nếu plan đó đang active thì Windows có thể đổi ngay); nút Đọc cấu hình Windows đọc nhóm của plan tương ứng, nếu chưa có plan riêng thì đọc plan đang active. Các trường trống giữ nguyên trong plan.
- Windows Power Mode vẫn là overlay: Best Efficiency và Best Performance đồng bộ các chỉ số CPU đã tồn tại trong overlay với plan đích qua powercfg. Balanced sử dụng overlay null. Chỉ ghi những chỉ số có giá trị cụ thể; `None` không bị tạo mới. Giao diện powercfg tiếng Anh và GUID overlay phải đúng; nếu không, dừng an toàn. Các nhóm khác ngoài CPU overlay chưa được đồng bộ. Không thay đổi các PPM profile/graphics override ngoài phạm vi này.
- Sao lưu overlay trước ghi và xác minh lại sau khi chuyển. Nếu ghi, kích hoạt hoặc xác minh thất bại, thử hoàn tác các chỉ số đã sửa, plan và mode hiện tại trước đó; lỗi hoàn tác được hiển thị. Quyền ghi phụ thuộc Windows; khi lỗi Access Denied, kiểm tra bằng Administrator một lần, không cài task/service để nâng quyền. Không tự tắt Energy Saver; Windows có thể không cho đổi mode khi đang bật.
- Ba profile cấu hình cũ vẫn được giữ. JSON schema 3, bản sao `profiles-before-v21.json` ở `%LOCALAPPDATA%\PowerProfile` khi nâng cấp từ schema cũ. Không tự sửa phần cứng khi cài. Chọn Tiết kiệm điện thủ công thành công một lần mới được áp dụng khi đăng nhập (15 giây sau lúc chạy với --tray). Checkbox có hiệu lực lưu ngay. Sau khi sửa profile phải áp dụng thử lại. Không khóa các thay đổi thủ công trong phiên làm việc.
- Hz chưa duyệt: kiểm tra driver, yêu cầu xác nhận trong 15 giây, thử hoàn tác nếu từ chối/hết hạn. Hz đã duyệt: không hỏi lại; màn hình không kết nối hoặc Hz không còn hỗ trợ không bị ép. Duyệt lại các mức Hz sau nâng cấp. Thay đổi màn hình áp dụng theo phiên làm việc. Không sửa EDID/CRU.
- MSI: nhận diện bốn mode đã đo (4,0 ECO; 2,1 hoặc 4,1 Smart Auto; 1,0 Extreme; 2,0 Balanced). Mọi profile được chọn cả bốn mục hoặc Giữ nguyên. **Chỉ đọc** và báo mục tiêu; chưa có giao thức setter xác minh trên Alpha 15 SDK 3.2026.1118.01. Không ghi Registry MSI, EC, firmware, điện áp, quạt; người dùng đổi MSI thủ công như trước. Không có chức năng MSI tự chuyển khi khởi động.

## Khôi phục

Nút Khôi phục trước v2.1 tắt tự áp dụng, phục hồi các giá trị overlay đã thay đổi bởi v2.1, Power Plan và Power Mode (nguồn điện hiện tại) đã ghi nhận trước lần áp dụng v2.1 đầu tiên, và yêu cầu xác nhận màn hình. Các plan riêng được giữ để tránh mất thiết lập; không tự xóa khi gỡ app. Bản sao v2 vẫn giữ trong JSON. Không tuyên bố hoàn tác các thay đổi đã thực hiện từ trước khi có v2.1. Overlay là thiết lập toàn hệ thống, không phải riêng mỗi app. Nếu hoàn tác lỗi, giữ bản sao để thử lại và xem thông báo. Không dùng `powercfg /restoredefaultschemes` vì có thể mất các plan tùy chỉnh.

## Kiểm thử bắt buộc trước khi dùng hằng ngày

1. Tắt tùy chọn startup; xác nhận version mới và backup JSON sau lần lưu/áp dụng đầu tiên. Chuyển Tiết kiệm điện, xác nhận Hz, kiểm tra `powercfg /list`, `powercfg /getactivescheme`, `powercfg /q OVERLAY_SCHEME_MIN SUB_PROCESSOR` và Windows Settings. Dùng Task Manager/HWiNFO để quan sát giới hạn CPU (không chỉ đọc plan).
2. Chuyển Cân bằng và Hiệu năng cao. Kiểm tra các plan riêng, Windows Power Mode, Overlay Max, EPP và min/max CPU; không giả định mode đã thành công chỉ vì plan đã kích hoạt. Nếu Windows không hỗ trợ Power Mode trên plan sao chép, app dừng và thử hoàn tác, cần chỉnh kiến trúc tiếp; không ép Registry.
3. Chuyển lại Tiết kiệm điện: Hz đã duyệt không cần hỏi lần nữa. Cắm/rút sạc, kết nối màn hình ngoài, kiểm tra thay đổi thủ công trong MSI Center không bị ghi đè.
4. Chọn lại Tiết kiệm điện, bật checkbox startup, thử restart. Nếu lỗi startup, mở app xem báo cáo. Kiểm tra tài nguyên và thử Khôi phục trước v2.1 trước khi coi đây là bản ổn định.

## Giới hạn kiểm chứng

Bản source chưa biên dịch hoặc kiểm thử Windows trong môi trường tạo gói. Workflow có bài test parsing overlay, mapping MSI, catalogue, serde và kiểm tra build; chúng không thay thế test phần cứng thật. Không cam kết 100% an toàn/tương thích hoặc RAM/CPU đã đo. Không tự động gửi lệnh MSI chưa xác minh.
