# PowerProfile 0.1.0 — Windows 11 (prototype)

Ứng dụng Rust / Win32 native, phát triển từ source powermode-tray 0.3.9 do người dùng cung cấp (commit c1323afc0e83d29e4b79680b76fc030bb9f6bafc). Không cần Store, WebView2, Electron, không thay thế Explorer, không ghi EC hay thay đổi firmware. Giao diện hiện tại bằng tiếng Anh.

**Trạng thái bàn giao:** mã nguồn thử nghiệm, chưa biên dịch hoặc chạy trên Windows. Môi trường tạo gói không có Rust compiler, Windows SDK, Inno Setup hoặc Windows runtime. Không có file EXE trong ZIP này. Quy trình CI bên dưới là đường dẫn để tạo EXE, chưa được chạy. Không cài hoặc dùng trên máy chính trước khi build thành công và thử nghiệm từng chức năng. Bộ cài chưa ký số.

## 1. Tạo bộ cài bằng GitHub Actions (không cài toolchain lên laptop)

1. Tạo repository GitHub mới (Private nếu muốn). Giải nén ZIP. Upload toàn bộ nội dung **bên trong** thư mục `PowerProfile` vào root của repo, gồm `Cargo.toml`, `src`, `assets`, `installer`, `build.rs`, `README.md`, các license, `Build-Setup.ps1`, `.github/workflows/release.yml`. Kiểm tra file workflow thực sự nằm đúng đường dẫn; nếu giao diện upload không nhận thư mục ẩn `.github`, dùng Add file > Create new file với tên `.github/workflows/release.yml` và dán nội dung file vào.
2. Vào Actions > Build Windows installer > Run workflow. Runner Windows sẽ chạy cargo check, cargo test, cargo build và Inno Setup. Nếu có lỗi, mở log; không bỏ qua bước check/test.
3. Sau khi job xanh, mở run đó > Artifacts > PowerProfile-Setup-x64. Giải nén artifact, tìm `dist/PowerProfile-Setup-x64.exe` (vị trí bên trong artifact có thể thay đổi theo Actions). Có cả ứng dụng portable `powerprofile.exe` và SHA256.txt.
4. Kiểm tra hash: `Get-FileHash .\PowerProfile-Setup-x64.exe -Algorithm SHA256`. Đối chiếu SHA256.txt. Hash kiểm tra tính toàn vẹn, không thay thế xác minh nguồn hoặc ký số.

Nếu muốn dùng Git CLI (không bắt buộc): từ thư mục source `git init`, `git add .`, `git commit -m "PowerProfile prototype"`, `git branch -M main`, `git remote add origin <URL repo của bạn>`, `git push -u origin main`. Đăng nhập GitHub theo hướng dẫn Git. Không chứa token trong source.

## 2. Build local (tùy chọn)

Cần Rust stable MSVC (https://rustup.rs/), Visual Studio Build Tools với Desktop development with C++ + Windows SDK, và Inno Setup 6 (https://jrsoftware.org/isdl.php). Mở Developer PowerShell for VS ở thư mục này. Chạy `powershell -NoProfile -ExecutionPolicy Bypass -File .\Build-Setup.ps1`. Không cần cài build tool nếu dùng Actions. Kết quả `dist\PowerProfile-Setup-x64.exe`. Cargo.lock được tạo ở lần build đầu tiên do fork thêm serde/serde_json; hãy commit lockfile sau khi CI xanh để tái lập build. Không tự tải binary hoặc sửa hệ thống khi build.

## 3. Cài đặt và sử dụng

- Thoát PowerMode Tray cũ trước để chỉ có một app quản lý. Không cần gỡ MSI Center. Chạy setup: đường dẫn mặc định `%LOCALAPPDATA%\Programs\PowerProfile`, có thể đổi; có Start Menu, mục Installed apps và tùy chọn Start at sign-in (mặc định tắt). Cài cho user hiện tại, không yêu cầu admin. Nếu Windows hoặc MSI SDK từ chối quyền thì báo lỗi, không tự nâng quyền.
- Chuột phải tray: chọn Best Power Efficiency, Balanced, Best Performance, Settings hoặc Quit. Double-click icon: mở settings. Đóng cửa sổ: thu nhỏ về tray. Start menu mở lại settings nếu app đang chạy. Icon xanh lá = efficiency, xanh dương = balanced, cam = performance. Tooltip báo nếu không đọc được mode. Icon neutral dùng hình cân bằng trong trạng thái không xác định; menu không đánh dấu sai mode.
- Chọn profile cần chỉnh ở đầu cửa sổ. Điền thông số cắm sạc và dùng pin. Ô trống = không thay đổi. `Capture current Windows` đọc giá trị trên Power Plan đang hoạt động và Hz màn hình đang kết nối. `Advanced power options` mở Control Panel gốc. Chỉ 10 thông số liệt kê được lưu theo profile; các thông số ngoài danh sách không được app tự sao lưu/ghi. `Save profile` chỉ ghi cấu hình, `Save + apply` mới áp dụng.
- Chọn Hz trong combo của mỗi màn đang kết nối (tối đa 2 màn trong UI). Chỉ hiện mode driver hỗ trợ ở độ phân giải/màu hiện tại. Display ID là interface path. Chế độ clone, dock, ID đổi sau kết nối lại hoặc màn hình có DRR chưa được thử nghiệm; capture lại khi cần. Không tạo custom resolution hoặc chỉnh CRU/EDID. Màn không kết nối được bỏ qua, không tự áp dụng lại khi hotplug. Sau khi đổi Hz, chọn Yes trong 15 giây; nếu không app sẽ thử phục hồi Hz cũ. Nếu mất tín hiệu vẫn không hồi phục thì restart Windows; app không lưu thay đổi Hz vào registry. Dialog xác nhận có thể vẫn hiện sau timeout. Không dùng thử trong game hoặc công việc chưa lưu.
- `Restore last applied profile once after login` + Save: nếu đã có profile áp dụng thành công và đã tạo startup shortcut từ installer thì app thử áp dụng lại sau 15 giây một lần. Không lặp lại lệnh để tranh chấp MSI. Nếu Energy Saver đang bật thì dừng và báo lỗi. Để Windows tự chọn mode theo pin/sạc thì bỏ tùy chọn này. Power mode chỉ được đặt cho nguồn hiện tại qua overlay API; AC/DC CPU được lưu riêng. Không tự chuyển profile theo nguồn hoặc hotplug.

## 4. Profile đề xuất cho Ryzen 5 5600H + RX 6600M (không tự áp dụng)

| Setting | Efficiency AC/DC | Balanced AC/DC | Performance AC/DC |
|---|---|---|---|
| CPU max MHz | 2200 / 2000 | 3300 / 2000 | 3800 / 2400 |
| CPU min % | 5 / 5 | 5 / 5 | 5 / 5 |
| CPU max % | 100 / 100 | 100 / 100 | 100 / 100 |
| Boost (0 off, 1 enabled, 3 efficient enabled) | 0 / 0 | 0 / 0 | 3 / 0 |
| EPP % | 80 / 85 | 40 / 85 | 25 / 75 |
| Cooling (0 passive, 1 active) | 1 / 0 | 1 / 0 | 1 / 0 |
| Hz | 60 nếu hỗ trợ | 120/144 nếu hỗ trợ | Tần số cao nhất đã kiểm tra ổn định |
| MSI label | ECO-Silent | Smart Auto | Smart Auto hoặc Extreme Performance |

Mọi thông số khác có thể để trống. Các mode mặc định không thay đổi Power Plan, màn hình hay MSI khi chưa nhập và lưu cấu hình. Giá trị đề xuất chỉ là điểm bắt đầu, firmware/CPPC/overlay có thể không tuân theo giới hạn tuyệt đối. Không ép xung hay nâng điện áp. Nếu MSI Extreme ghi đè cài đặt Windows hoặc nóng, đổi về Smart Auto/Balanced.

## 5. MSI Center — tích hợp thử nghiệm, chưa xác nhận trên Alpha 15

Tham khảo giao thức localhost của https://github.com/prakhyat798/MSI-Center-Lite (MIT). Dự án đó chỉ xác nhận thử nghiệm trên một MSI Katana và không công bố mapping Smart Auto. PowerProfile đọc ID của Base Module và port SDK từ Registry (chỉ đọc), gửi request đến 127.0.0.1, giữ các trường JSON khác và chỉ đổi Index; sau khi SDK trả thành công sẽ đọc lại Index. Không đổi chế độ pin sạc, GPU/MUX, quạt tùy chỉnh, điện áp, EC. Không tắt dịch vụ MSI. Không mặc định đoán index cho ECO-Silent hoặc Smart Auto.

1. Giữ MSI Center và các dịch vụ nền. Chọn profile PowerProfile. Chọn label MSI phù hợp trong UI.
2. Trong MSI Center, chọn chế độ tương ứng thủ công. Quay lại PowerProfile, nhấn `Learn current` và xác nhận. Kiểm tra index trả về. Save. Việc Learn chỉ đọc. Nếu SDK không truy cập được, giữ Not linked và chỉnh MSI thủ công.
3. Lặp lại cho 3 profile. Nếu hai chế độ khác nhau trả cùng index, app từ chối liên kết trùng đã lưu. Smart Auto có thể là AI engine khác biệt, index có thể thay đổi theo tác vụ; **không liên kết Smart Auto nếu không chứng minh được index phân biệt ổn định**. Dùng MSI Center để chọn thủ công. Readback index không xác minh nhiệt, quạt, công suất hoặc AI engine thực sự đang hoạt động.
4. Thử chuyển profile từ tray; kiểm tra MSI Center hiện đúng chế độ. Nếu không, Clear binding + Save và dùng thủ công. Không chạy admin chỉ để ép hoạt động.

## 6. An toàn, khôi phục, giới hạn

- Snapshot ban đầu của 10 thông số power, mode, display và MSI index (nếu được liên kết) lưu tại `%LOCALAPPDATA%\PowerProfile\profiles.json`; không xóa file này trước khi restore. `Restore original settings` dùng snapshot, có thể cần tắt Energy Saver và đúng active plan. Chỉ khôi phục phạm vi app quản lý; không khôi phục thay đổi ngoài app hoặc các chính sách MSI khác.
- App dùng PowerGet/SetActiveScheme và PowerRead/Write AC/DC trên active plan đã capture. Nếu plan đổi, dừng ghi. Nếu ghi lỗi hoặc readback không khớp, thử rollback những giá trị vừa ghi. MSI thực hiện trước, sau đó CPU, overlay, Hz. Có thể thành công một phần, ví dụ MSI thành công nhưng Power Plan đã đổi hoặc display bị từ chối. Dialog lỗi báo những bước đã hoàn thành; không có transaction xuyên suốt MSI/Windows/display. Không có backup toàn bộ hệ thống.
- App chỉ poll mode mỗi 2 giây; không tự ép lại nếu Windows/MSI đổi mode sau đó. Tài nguyên thực tế chưa đo. Có xử lý TaskbarCreated để thêm lại icon sau khi Explorer restart. API overlay không được Microsoft công bố chính thức. Không tự tắt Energy Saver, Security hoặc Windows Update.
- Trước khi uninstall: nếu cần trở về cấu hình ban đầu, mở app, Restore original settings, xác nhận trên Windows và MSI Center. Quit. Settings > Apps > Installed apps > PowerProfile > Uninstall. Setup giữ profile backup để có thể dùng lại; nếu không cần, xóa `%LOCALAPPDATA%\PowerProfile` thủ công sau khi xác nhận. Không tự hoàn tác mọi thay đổi khi uninstall.

## 7. Checklist kiểm thử Windows (chưa chạy)

- Build check/test/Release/installer thành công; install và uninstall đúng path, không cần admin.
- Bật/tắt từng mode và so sánh với Settings > Power & battery; khi Energy Saver on phải báo lỗi, không âm thầm báo thành công.
- Save/reopen profile, reboot với và không bật Restore. Kiểm tra `powercfg /qh SCHEME_CURRENT SUB_PROCESSOR` và giá trị AC/DC; thử một giá trị an toàn trước.
- Màn hình trong/ngoài, 60/144 Hz; thử cancel/timeout, rút màn ngoài, độ phân giải khác. Không test trong game. Xác nhận màn hình không nhấp nháy và audio vẫn hoạt động.
- MSI: bắt đầu bằng đọc index, kiểm tra mapping trên đúng model. Kiểm tra Fn/quạt/nhiệt độ. Nếu sai, tắt binding. Kiểm tra Windows mode không bị MSI đổi lại.
- Đo `Get-Process powerprofile | Select ProcessName,WorkingSet64,PrivateMemorySize64,CPU` khi idle. Kiểm tra Explorer restart và Windows reboot.

## Nguồn và giấy phép

Fork của powermode-tray 0.3.9, Akira Shimosako, MIT OR Apache-2.0: https://github.com/simosako/powermode-tray. Giữ LICENSE-MIT và LICENSE-APACHE. Giao thức MSI tham khảo MSI-Center-Lite, prakhyat798, MIT, xem LICENSE-MSI. Không kèm MSI binary. API display: https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-changedisplaysettingsexw .
