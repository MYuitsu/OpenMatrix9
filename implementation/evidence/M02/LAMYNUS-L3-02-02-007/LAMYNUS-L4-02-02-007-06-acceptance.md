# LAMYNUS-L4-02-02-007-06 — Cross Viewport Coordinate Consistency acceptance

- **Status:** `AUTOMATED_TARGET_VALIDATED_MANUAL_UI_PENDING`
- **Positive oracle:** Cùng điểm world hiển thị/tái nhập giống nhau khi đổi Top→Front→Perspective
- **Negative oracle:** Thay camera không thay đổi world tọa độ của điểm lưu
- **Acceptance:** The same world point remains identical through Top, Front and Perspective; changing the camera does not rewrite its coordinates.
- **Evidence:** lamynus-app cplane_coordinate_input: 10 passed; lamynus-scene coordinate_frame: 4 passed; lamynus-scene camera_grid: 5 passed
- **Manual gate:** M02-UI review pending; automated checks are not human approval.
