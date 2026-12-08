# PowerProfile 0.2.0 — bản cập nhật thử nghiệm

Trình quản lý điện năng Windows 11, Rust + Win32. Dựa trên PowerMode Tray (Akira Shimosako); giữ LICENSE-MIT và LICENSE-APACHE. Không có service mới, Electron, WebView2, hook bàn phím hoặc thao tác EC.

## Cài đặt / cập nhật

- GitHub Actions → Build Windows installer → Run workflow → tải artifact PowerProfile-Setup-x64. Chạy Setup, chọn thư mục cài v1 (ví dụ trên ổ M), chọn tự khởi động cùng Windows. AppId không đổi.
- Thoát PowerProfile v1 trước khi cập nhật. Cấu hình cũ nằm ở `%LOCALAPPDATA%\PowerProfile\profiles.json` và được giữ; 10 chỉ số đầu giữ nguyên. Sao lưu file này trước khi cài. Không gỡ app cũ nếu muốn cài đè.
- Bản này chưa được biên dịch/kiểm thử trên Windows trong môi trường tạo source. GitHub Actions có cargo check/test/build, sau đó mới tạo installer. Không tuyên bố bản phát hành ổn định trước khi kiểm thử máy thật.

## Cách dùng

- Chuột phải tray: chọn 3 profile. Nhấn đúp: mở cấu hình. Ba nút đầu trong cửa sổ chọn profile để **chỉnh sửa**, không áp dụng tức thì.
- Nhóm Thông dụng: 10 thông số v1; Tất cả: 169 mục từ 20 nhóm powercfg /qh trên mẫu máy Alpha 15. Chọn nhóm và trang để chỉnh. Các mục dạng enum có dropdown, số có đơn vị. Loại gói điện chỉ đọc. Giá trị trống/giữ nguyên không thay đổi. Windows có thể không hỗ trợ một số mục trên hardware cụ thể; Power API đọc lại trước khi ghi, kiểm tra phạm vi và hoàn tác các thay đổi đã ghi nếu thất bại. Không thay đổi thuộc tính ẩn của Windows.
- Đọc cấu hình Windows: chỉ đọc nhóm đang chọn (hoặc tất cả nếu chọn Tất cả) và màn hình; không tự lưu. Không đọc toàn bộ rồi áp dụng mù quáng. Cài đặt advanced có thể ảnh hưởng ngủ, pin hoặc hiệu năng; chỉ chỉnh mục bạn hiểu.
- Lưu profile: lưu dữ liệu, không áp dụng. Lưu và áp dụng: áp dụng lần lượt Power Options, Power Mode, Hz; hiển thị kết quả riêng từng phần. Các phần có thể thành công/thất bại độc lập. Không tự tắt Energy Saver. Windows có thể từ chối đổi mode khi Energy Saver bật. Không đổi power plan đang dùng sang plan khác.
- Hz: tối đa 2 màn hiển thị trong UI, nhận các tần số Windows công bố tại độ phân giải hiện tại. Dùng ID thiết bị, bỏ qua màn đã ngắt. Khi đổi Hz thủ công, phải xác nhận trong 15 giây, nếu không yêu cầu khôi phục. Khi login chỉ áp dụng các tần số đã xác nhận trước đó, không hiện hộp thoại. Khi cài đè v1 phải xác nhận Hz một lần trong v2. Không chỉnh EDID, CRU hay registry display override. Tần số hiện dùng chung cho AC/DC; thông số Power Options tách AC/DC.
- Khôi phục gốc: khôi phục các mục app đã sao lưu và Hz, không tự khôi phục MSI; tắt áp dụng lúc đăng nhập. Sao lưu gốc cũ giữ nguyên và mở rộng khi app lần đầu thay đổi mục mới. Không có bảo đảm hoàn tác phần cứng trong trường hợp driver từ chối.
- Tự khởi động: nếu chọn shortcut startup của installer và bật checkbox trong app, sau đăng nhập 15 giây app áp dụng **Tiết kiệm điện** một lần, không lấy mode cuối. Với profile chưa cấu hình, chỉ các mục đã lưu được áp dụng. Không tự áp lại khi resume, đổi mode thủ công, cắm/rút sạc hay mở MSI Center. Tray đọc Power Mode mỗi 5 giây, không ghi định kỳ. Nếu dùng MSI Center hoặc Windows chỉnh tay, app không ghi đè cho tới lần chọn profile sau hoặc login sau.

## MSI Center — giới hạn rõ ràng

Ghi nhận từ Alpha 15: ECO-Silent (Mode=4, Intelligent=0), Smart Auto (Mode=4, Intelligent=1), Extreme Performance (Mode=2, Intelligent=0). Hai cổng 32683/33683 đang do CentralServer nghe. Đây chỉ là trạng thái Registry, **không phải mã lệnh gửi SDK**. Giao thức tham khảo MSI-Center-Lite (https://github.com/prakhyat798/MSI-Center-Lite) không xác nhận Smart Auto trên Alpha 15; bản v1 đã timeout khi truy vấn.

V2 bỏ Learn/Clear binding và bỏ gửi lệnh socket chưa xác minh. Đọc Mode/Intelligent bằng RegGetValueW (chỉ đọc), hiển thị MSI hiện tại khi mở cửa sổ hoặc bấm Đọc trạng thái. Profile lưu tên chế độ mong muốn; nếu khác với hiện tại, báo cần chọn thủ công. **Chưa tự đổi User Scenario**, không giả vờ đã làm được. Không ghi Registry MSI, firmware, EC, fan, battery charge limit hoặc GPU MUX. MSI không cản việc đổi Windows. Không cần mở MSI Center chỉ để xem trạng thái; để đổi MSI thì vẫn dùng MSI Center cho tới khi có giao thức tương thích xác nhận.

## Kiểm thử trước khi dùng hằng ngày

1. Build CI thành công; chạy app trên Windows 11, kiểm tra cửa sổ, tiếng Việt, menu tray và ba profile cũ còn nguyên.
2. Nhóm Thông dụng → Đọc cấu hình, đối chiếu powercfg /qh. Thử một thay đổi nhỏ, Save không được thay đổi Windows; Save + Apply phải phản ánh đúng.
3. Kiểm tra dropdown nhóm, chuyển trang không làm mất dữ liệu đã nhập, AC/DC, màn hình thứ hai, xác nhận Hz và hoàn tác nếu chọn No.
4. Chọn ECO và lưu/apply; chọn Performance rồi restart, chờ 15 giây, kiểm tra Windows trở về ECO. Nếu Energy Saver/SDK khác ghi đè thì xem báo cáo; không cố ép lặp lại.
5. Chỉnh User Scenario trong MSI Center sau khi chọn profile, kiểm tra app không ép về mục tiêu; mở cửa sổ/đọc trạng thái để đối chiếu.
6. Task Manager kiểm tra CPU/RAM khi ẩn và khi mở; chưa có số đo v2. Không cài thêm service/runtime.

License notices: see LICENSE-MIT, LICENSE-APACHE, LICENSE-MSI. Source-derived catalogue contains GUIDs/metadata only, not raw diagnostic logs, account names, IP addresses or device serials.
