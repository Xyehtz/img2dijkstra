// Following tutorial on https://www.youtube.com/watch?v=zcfixnuJFXg

use opencv::{Result, highgui, prelude::*, videoio};

fn main() -> Result<()> {
    
    // Create a basic video object that will get the output from a source
    let mut cam = videoio::VideoCapture::new(0, videoio::CAP_ANY)?;

    // Create the window that will be used to display the video/image
    highgui::named_window("Window", highgui::WINDOW_FULLSCREEN)?;

    // Create the frame that will contain the contents of the video/image
    let mut frame = Mat::default();

    // Display the webcam output constantly with a loop
    loop {
        // Get the output from the camera source
        cam.read(&mut frame)?;
    
        // Display the contents to the user
        highgui::imshow("Window", &frame)?;
        
        // Set key value to 1 to get the value of the key
        let key = highgui::wait_key(1)?;
        
        // The loop will continue forever unless q is pressed. The ASCII binding needs to be provided
        if key == 113 {
            break;
        }
    }

    Ok(())
}
