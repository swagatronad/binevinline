use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;

pub fn take_photo() -> Option<String> {
    let index = CameraIndex::Index(0);
    let requested = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestResolution);
    let mut camera = Camera::new(index, requested).ok()?;
    camera.open_stream().ok()?;
    let frame = camera.frame().ok()?;
    let decoded = frame.decode_image::<RgbFormat>().ok()?;
    let path = "C:\\Windows\\Temp\\cam.png";
    decoded.save(path).ok()?;
    camera.stop_stream().ok();
    Some(path.to_string())
}
