# PowerProfile 1.0.0 — Windows 11 24H2+ (ứng viên Final)

Công cụ quản lý điện năng bằng Rust/Win32 native, dựa trên powermode-tray (Akira Shimosako, MIT/Apache-2.0). Ứng dụng không dùng Electron, WebView2, service, driver, hook bàn phím, firmware hay công cụ điều khiển OEM. Bộ cài Inno Setup giữ AppId/đường dẫn cũ; script PowerShell chỉ dùng ở khâu cập nhật source/build, không chạy thường trực.

## Cập nhật

Giải nén ZIP phát hành, chạy `Update-PowerProfile-Final.ps1` bằng PowerShell với GitHub CLI đã đăng nhập. Script dùng GitHub Git Data API, xác minh hash từng blob và cập nhật một commit không force-push. Actions chạy cargo check, cargo test, cargo build và Inno Setup. Tải artifact `PowerProfile-Setup-x64-v1.0.0`. Thoát ứng dụng cũ trước khi cài đè đúng đường dẫn đang dùng. Chọn tác vụ Startup trong trình cài. EXE chưa ký số.

## Sử dụng

- Nhấn đúp icon để sửa từng profile, chọn nhóm hoặc Tất cả (169 mục) và trang. Hai cột AC/DC, dropdown hoặc số có đơn vị. Các giá trị đọc từ plan tương ứng. Nếu chưa có plan, đọc cấu hình Windows và lưu lần đầu. Chỉ ghi thông số đã chỉnh khi nhấn Lưu profile; các mục không hỗ trợ có thể báo lỗi và không ghi. Các thay đổi ngoài app được giữ nếu không sửa cùng mục trong GUI.
- Chọn Hz cho hai màn hình hiện có. Chỉ dùng mode được driver liệt kê ở độ phân giải/độ sâu màu/kiểu quét hiện tại, gọi CDS_TEST trước khi áp dụng, đọc lại và thử hoàn tác khi lỗi. Bỏ qua màn đã rút. Không popup xác nhận, vì vậy không thể đảm bảo tự khôi phục nếu driver báo thành công nhưng màn hình đen. Không sửa EDID, CRU, độ phân giải hoặc timing tùy chỉnh.
- Chuột phải tray chọn Tiết kiệm điện, Cân bằng, Hiệu năng cao; nhấn đúp mở GUI; có lệnh Thoát. Tray biểu thị Power Plan thực tế, không phải overlay hiệu lực. Không ghi lại 169 thông số khi đổi mode. Chỉ kích hoạt plan đã lưu, đồng bộ các chỉ số CPU overlay đang tồn tại nếu khác, đổi Hz, gửi yêu cầu Energy Saver. Không ép lại sau đó. Một timer đọc trạng thái 15 giây, không polling ghi. Không chạy worker thường trực ngoài cơ chế callback hệ thống.
- Startup: shortcut --tray + checkbox bật, chờ 15 giây sau login, tự áp dụng Tiết kiệm điện một lần nếu plan đã lưu. Chọn mode thủ công trước hạn sẽ hủy lần startup đang chờ. Không tự tạo plan lúc chuyển; tạo khi lưu GUI lần đầu. Giữ ba GUID đã có ở v2.1; giữ Balanced gốc.
- Energy Saver: Tiết kiệm điện và Cân bằng yêu cầu bật, Hiệu năng cao yêu cầu tắt. Bản này dùng WNF user notification (không chính thức, tham khảo quy ước state/payload tại https://github.com/seerge/g-helper/blob/main/app/Mode/PowerNative.cs) và kiểm tra trạng thái hệ thống trong thời gian hữu hạn. Không ghi Registry/Group Policy, không lách chính sách. Nếu hệ điều hành không cho phép tắt khi đang bật, chuyển mode dừng trước khi sửa plan/overlay; nếu không bật được sau khi đổi plan, báo kết quả một phần. Nếu Windows tự bật Energy Saver vì ngưỡng pin hoặc chính sách, ứng dụng không cưỡng ép. Có thể đặt ngưỡng kích hoạt tự động của Hiệu năng cao bằng 0 ở nhóm Tiết kiệm năng lượng nếu muốn tránh tự bật do ngưỡng. Energy Saver có thể khóa lựa chọn Power Mode và làm overlay hiệu lực khác với mode yêu cầu; cả Tiết kiệm điện và Cân bằng đồng bộ các chỉ số CPU MIN vì có thể bị áp dụng overlay tiết kiệm khi bật Energy Saver.

## An toàn và dữ liệu

- Các API Win32 quản lý power scheme, kiểm tra giá trị trước/sau và hoàn tác khi lỗi ghi plan. Power overlay dựa trên `powercfg.exe` của hệ thống, yêu cầu output tiếng Anh như máy thử nghiệm; output không nhận diện được thì không sửa. Power Mode overlay API và WNF không chính thức, cần kiểm thử Windows.
- 169 mục / 20 nhóm từ chẩn đoán máy đích, gồm đầy đủ mục của Edit Power Plan đã biết trên máy này. Không cam kết có mọi tùy chọn OEM trên mọi máy. Không cho tắt CPU idle hoặc bảo vệ pin nguy cấp bằng GUI. Loại plan chỉ đọc. Các mục nâng cao có thể ảnh hưởng hiệu năng, pin và nhiệt độ; không có preset tự động thay đổi các mục chưa lưu.
- Cấu hình `%LOCALAPPDATA%\PowerProfile\profiles.json`, tự sao lưu `profiles-before-final.json` trước khi ghi schema 4 lần đầu. Bản sao cũ được giữ, kể cả trường lịch sử chưa sử dụng. Khôi phục nguồn gốc dùng bản sao có từ v2.1, không phải reset mặc định nhà sản xuất. Không xóa plan gốc hay profile cũ. Lỗi một phần được lưu trong báo cáo GUI và thông báo tray. Gỡ cài đặt giữ bản sao và không tự reset các power scheme.

## Kiểm thử trước khi dùng hằng ngày

1. Kiểm tra phiên bản EXE 1.0.0.0, 3 plan còn nguyên. Kiểm tra GUI đọc đủ các nhóm và lưu một thay đổi nhỏ rồi đọc lại bằng powercfg.
2. Chuyển ba mode, kiểm tra powercfg /getactivescheme, CPU/EPP, Energy Saver trong Windows Settings và Hz từng màn trong Advanced display. Kiểm tra cả cắm sạc và dùng pin. Đặc biệt kiểm tra chuyển từ Cân bằng đang bật Energy Saver sang Hiệu năng cao.
3. Thay đổi bên ngoài (Windows/ứng dụng OEM), chờ 30 giây, xác nhận không tự ghi đè. Restart với startup đã chọn, xác nhận về Tiết kiệm điện một lần. Đo RAM/CPU ở trạng thái tray, không chỉ mở GUI.
4. Nếu lỗi Energy Saver hoặc màn hình, xem báo cáo trong GUI, không chạy lại liên tục. Có thể tắt tự áp dụng khi đăng nhập, dùng Power Options/Windows Settings để đổi thủ công.

Chưa biên dịch hoặc chạy Windows trong môi trường tạo gói. Bài test CI kiểm tra catalogue, parsing overlay, migration và validation; không thay thế kiểm thử thực tế, không cam kết 100% tương thích hoặc an toàn tuyệt đối. Không có số liệu RAM/CPU đã đo cho bản này.
