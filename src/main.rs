// Following tutorial on https://www.youtube.com/watch?v=zcfixnuJFXg

use opencv::{Result, core::{AlgorithmHint, Rect, Scalar, Size, Vector}, highgui, imgproc, objdetect, prelude::*, videoio };

fn main() -> Result<()> {

    // Create a basic video object that will get the output from a source
    let mut cam = videoio::VideoCapture::new(0, videoio::CAP_ANY)?;

    // Get the XML that contains the information about face detection
    // assign it to a cascade classifier for object detection
    let xml = "/usr/share/opencv4/haarcascades/haarcascade_frontalface_default.xml";
    let mut face_detector = objdetect::CascadeClassifier::new(xml)?;

    let mut img = Mat::default();

    while highgui::wait_key(1)? < 0 {
        // Send the output being received from the camera to the img object
        cam.read(&mut img)?;

        // Create another img object that will hold a gray version of the image
        let mut gray_img = Mat::default();
        imgproc::cvt_color(&img, &mut gray_img, imgproc::COLOR_BGR2GRAY, 0, AlgorithmHint::ALGO_HINT_DEFAULT)?;

        // Display the camera output in grayscale
        // highgui::imshow("Grayscale", &gray_img)?;
        // highgui::wait_key(1)?;

        // Create the rectangle where the face will be recognized
        let mut faces = Vector::<Rect>::new();
        face_detector.detect_multi_scale(&gray_img, &mut faces, 1.1, 2, objdetect::CASCADE_SCALE_IMAGE, Size::new(30, 30), Size::new(0, 0))?;

        println!("{:?}", faces); // Print the values of the detected faces

        // If there are faces recognized, go thorugh them and draw the rectangle
        if faces.len() > 0 {
            for face in faces.iter() {
                imgproc::rectangle(&mut img, face, Scalar::new(0f64, 255f64, 0f64, 0f64), 2, imgproc::LINE_8, 0)?;
            }
        }

        // Display the video
        highgui::imshow("Face Detection", &img)?;
    }

    Ok(())
}
