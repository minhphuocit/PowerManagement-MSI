# PowerProfile 1.0.1 — Windows 11 24H2+ (ứng viên Final)

Công cụ quản lý điện năng bằng Rust/Win32 native, dựa trên powermode-tray (Akira Shimosako, MIT/Apache-2.0). Ứng dụng không dùng Electron, WebView2, service, driver, hook bàn phím, firmware hay công cụ điều khiển OEM. Bộ cài Inno Setup giữ AppId/đường dẫn cũ; script PowerShell chỉ dùng ở khâu cập nhật source/build, không chạy thường trực.

## Cập nhật

Giải nén ZIP phát hành, chạy `Update-PowerProfile-v101.ps1` bằng PowerShell với GitHub CLI đã đăng nhập. Script dùng GitHub Git Data API, xác minh hash từng blob và cập nhật một commit không force-push. Actions chạy cargo check, cargo test, cargo build và Inno Setup. Tải artifact `PowerProfile-Setup-x64-v1.0.1`. Thoát ứng dụng cũ trước khi cài đè đúng đường dẫn đang dùng. Chọn tác vụ Startup trong trình cài. EXE chưa ký số.

## Sử dụng

- Nhấn đúp icon để sửa từng profile, chọn nhóm hoặc Tất cả mục phù hợp và trang. Hai cột AC/DC, dropdown hoặc số có đơn vị. Các giá trị đọc từ plan tương ứng. Nếu chưa có plan, đọc cấu hình Windows và lưu lần đầu. Chỉ ghi thông số đã chỉnh khi nhấn Lưu profile; các mục không hỗ trợ có thể báo lỗi và không ghi. Các thay đổi ngoài app được giữ nếu không sửa cùng mục trong GUI.
- Chọn Hz cho hai màn hình hiện có. Chỉ dùng mode được driver liệt kê ở độ phân giải/độ sâu màu/kiểu quét hiện tại, gọi CDS_TEST trước khi áp dụng, đọc lại và thử hoàn tác khi lỗi. Bỏ qua màn đã rút. Không popup xác nhận, vì vậy không thể đảm bảo tự khôi phục nếu driver báo thành công nhưng màn hình đen. Không sửa EDID, CRU, độ phân giải hoặc timing tùy chỉnh.
- Chuột phải tray chọn Tiết kiệm điện, Cân bằng, Hiệu năng cao; nhấn đúp mở GUI; có lệnh Thoát. Tray biểu thị Power Plan thực tế, không phải overlay hiệu lực. Không ghi lại toàn bộ thông số khi đổi mode. Chỉ kích hoạt plan đã lưu, đồng bộ các chỉ số CPU overlay đang tồn tại nếu khác, đổi Hz. Không ép lại sau đó. Một timer đọc trạng thái 15 giây, không polling ghi. Không chạy worker thường trực.
- Startup: shortcut --tray + checkbox bật, chờ 15 giây sau login, tự áp dụng Tiết kiệm điện một lần nếu plan đã lưu. Chọn mode thủ công trước hạn sẽ hủy lần startup đang chờ. Không tự tạo plan lúc chuyển; tạo khi lưu GUI lần đầu. Giữ ba GUID đã có ở v2.1; giữ Balanced gốc.

## An toàn và dữ liệu

- Các API Win32 quản lý power scheme, kiểm tra giá trị trước/sau và hoàn tác khi lỗi ghi plan. Power overlay dựa trên `powercfg.exe` của hệ thống, yêu cầu output tiếng Anh như máy thử nghiệm; output không nhận diện được thì không sửa. Power Mode overlay API không chính thức, cần kiểm thử Windows.
- Danh sách biên tập được lọc theo nhóm hiệu năng, nhiệt và điện, chỉ gồm mục không bị Windows ẩn (PowerReadSettingAttributes) và đọc được từ Balanced gốc. Catalogue cũ giữ nguyên chỉ để tương thích index cấu hình và hoàn tác. Không cam kết trùng mọi mục OEM trong Control Panel. Không cho tắt CPU idle hoặc bảo vệ pin nguy cấp bằng GUI. Loại plan chỉ đọc. Các mục nâng cao có thể ảnh hưởng hiệu năng, pin và nhiệt độ; không có preset tự động thay đổi các mục chưa lưu.
- Cấu hình `%LOCALAPPDATA%\PowerProfile\profiles.json`, tự sao lưu `profiles-before-final.json` trước khi ghi schema 4 lần đầu. Bản sao cũ được giữ; schema 5 sao lưu vào profiles-before-v101.json trước khi cập nhật dữ liệu. Khôi phục nguồn gốc dùng bản sao có từ v2.1, không phải reset mặc định nhà sản xuất. Không xóa plan gốc hay profile cũ. Lỗi một phần được lưu trong báo cáo GUI và thông báo tray. Gỡ cài đặt giữ bản sao và không tự reset các power scheme.

## Kiểm thử trước khi dùng hằng ngày

1. Kiểm tra phiên bản EXE 1.0.1.0, 3 plan còn nguyên. Kiểm tra GUI đọc đủ các nhóm và lưu một thay đổi nhỏ rồi đọc lại bằng powercfg.
2. Chuyển ba mode, kiểm tra powercfg /getactivescheme, CPU/EPP và Hz từng màn trong Advanced display. Kiểm tra cả cắm sạc và dùng pin.
3. Thay đổi bên ngoài (Windows/ứng dụng OEM), chờ 30 giây, xác nhận không tự ghi đè. Restart với startup đã chọn, xác nhận về Tiết kiệm điện một lần. Đo RAM/CPU ở trạng thái tray, không chỉ mở GUI.
4. Nếu lỗi Power Mode hoặc màn hình, xem báo cáo trong GUI, không chạy lại liên tục. Có thể tắt tự áp dụng khi đăng nhập, dùng Power Options/Windows Settings để đổi thủ công.

Chưa biên dịch hoặc chạy Windows trong môi trường tạo gói. Bài test CI kiểm tra catalogue, parsing overlay, migration và validation; không thay thế kiểm thử thực tế, không cam kết 100% tương thích hoặc an toàn tuyệt đối. Không có số liệu RAM/CPU đã đo cho bản này.
Không tự bật/tắt Battery Saver hoặc Energy Saver, không đăng ký theo dõi trạng thái và không hiển thị trong GUI. Windows có thể giới hạn Power Mode khi tiết kiệm năng lượng đang bật thủ công; app báo kết quả một phần, vẫn giữ plan đã chọn và không cố vượt chính sách. Balanced không ghi MIN overlay.
