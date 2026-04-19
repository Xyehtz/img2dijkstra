// Following tutorial on https://www.youtube.com/watch?v=zcfixnuJFXg

use opencv::{Result, highgui, prelude::*, videoio};

fn main() -> Result<()> {
    
    // Create a basic video object that will get the output from a source
    let mut cam = videoio::VideoCapture::new(0, videoio::CAP_ANY)?;

    // Create the window that will be used to display the video/image
    highgui::named_window("Window", highgui::WINDOW_FULLSCREEN)?;

    // Create the frame that will contain the contents of the video/image
    let mut frame = Mat::default();

    // Get the output from the camera source
    cam.read(&mut frame)?;

    // Display the contents to the user
    highgui::imshow("Window", &frame)?;
    
    // The application will only stop execution until a key is pressed
    highgui::wait_key(0)?;

    Ok(())
}
