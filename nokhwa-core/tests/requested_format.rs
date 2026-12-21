use nokhwa_core::types::{CameraFormat, FrameFormat, RequestedFormat, RequestedFormatType};

#[test]
fn closest_format_uses_frame_rates_of_closest_supported_resolution() {
    let formats = [
        CameraFormat::new_from(640, 480, FrameFormat::MJPEG, 30),
        CameraFormat::new_from(1280, 720, FrameFormat::MJPEG, 15),
        CameraFormat::new_from(1280, 720, FrameFormat::MJPEG, 60),
        CameraFormat::new_from(1280, 720, FrameFormat::YUYV, 30),
    ];
    let request = RequestedFormat::with_formats(
        RequestedFormatType::Closest(CameraFormat::new_from(1000, 700, FrameFormat::MJPEG, 30)),
        &[FrameFormat::MJPEG, FrameFormat::YUYV],
    );

    assert_eq!(
        request.fulfill(&formats),
        Some(CameraFormat::new_from(1280, 720, FrameFormat::MJPEG, 15))
    );
}
