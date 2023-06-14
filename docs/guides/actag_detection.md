# Detecting AcTags

![Alt text](../../actag_families/image_files/example_images/BadgeFigureJustDetection.png "AcTags detected by a camera and a sonar.")

AcTags are fiducial markers that can be detected through both light and sound. Detection through light is achieved by taking advantage of the contrast between the dark acoustic foam and the light aluminum surface, which enables an AcTag to be seen by a camera. Detection through sound, on the other hand, is accomplished by the contrast of the scattering effects between rough and smooth surfaces. The rough surface of the acoustic foam generates high intensity returns even when the AcTag is not perpendicular to the sound wave. However, the smooth aluminum surface only reflects high intensities when it is perpendicular to the sonar, thus producing regions of light and dark pixels in the sonar that allow the AcTag to be detected.

The [actag](https://bitbucket.org/frostlab/actag/src/master/) repository and [apriltag](https://github.com/AprilRobotics/apriltag) repository can be used to detect AcTags in a sonar and camera, respectively. To detect an AcTag in a sonar view, see [Detecting AcTags with a Sonar](#markdown-header-detecting-actags-with-a-sonar). To detect AcTags in a camera view, see [Detecting AcTags with a Camera](#markdown-header-detecting-actags-with-a-camera).


(markdown-header-detecting-actags-with-a-sonar)=
## Detecting AcTags with a Sonar

![Alt text](../../actag_families/image_files/example_images/ResultImage.png "AcTag detected by a sonar.")

### Prerequisites
To use this library, you will need to have Python 3.9 or higher installed. Download the [actag](https://bitbucket.org/frostlab/actag/src/master/) repository onto your computer, and then install any necessary dependencies by running the following command in the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) folder:

```
pip install -r requirements.txt
```

You will also need to navigate to the [actag_detection_rust](https://bitbucket.org/frostlab/actag/src/master/actag_detection_rust/) folder and follow the instructions in the README.md to install the optimized functions for improved performance.


### How to Detect AcTags with a Sonar
Once an AcTag has been captured in a sonar image, you can use the {class}`AcTag <actag.AcTag>` class to detect it. The {class}`AcTag <actag.AcTag>` class takes a sonar image as input, and returns a list of all the detected tags. For each tag, the tag id, corner indices, and corner range and azimuth values will be returned. Follow the steps below to use the {class}`AcTag <actag.AcTag>` class:

1. Import the {class}`AcTag <actag.AcTag>` class:
```
from actag import AcTag
```

2. Initialize an AcTag object. See the {class}`AcTag <actag.AcTag>` class for information on the parameters. For example: 
```
actagDetector = AcTag(min_range=0.1, max_range=1.5, horizontal_aperture=1.0472, 
                      vertical_aperture=0.20944, tag_family="AcTag24h10", 
                      tag_size=0.130628571428644)
```

*NOTE: If you are using an AcTag family that you generated yourself, you will need to pass the path to the AcTag family file in the ```tag_family``` parameter instead of the AcTag family name. For example:*
```python 
tag_family="/home/user/actag/actag_families/generated_families/AcTag24h4.java"
```

3. Call {meth}`run_detection <actag.AcTag.run_detection>` with the sonar image. For example: 
```
detected_tags = detector.run_detection(my_sonar_image)
```
Note that the sonar image should be a 2D numpy array with the format: 
```
[[(0, 0),  ...,  (0, -1)],        [[(max_range, max_azimuth), ..., (max_range, min_azimuth)],
[    ...,  ...,    ...  ],   ->    [         ...,             ...,            ...,         ],
[(-1, 0),  ..., (-1, -1)]]         [(min_range, max_azimuth), ..., (min_range, min_azimuth)]]
```
You can also run the detection algorithm with a visualization of each step using {meth}`visualize_detection <actag.AcTag.visualize_detection>`. For example:
```
detected_tags = detector.visualize_detection(my_sonar_image)
```

4. Parse the results.  ```detected_tags``` will be a list of each of the detected tags. Each detected tag is a list of the form ```[tag_id, corner_indices, range_and_azimuth_values]```. ```tag_id``` is an integer value indicating the tag ID in the specified tag family. ```corner_indices``` is a 2D numpy array containing ```[row, column]``` pairs for each of the four corners of the tag. The top-left tag corner is first, followed by the top-right, and around in a clockwise fashion. Note that "top-left" refers to the corner in the top-left of the AcTag's image file, not the corner which happens to appear in the top-left of the current sonar image. ```range_and_azimuth_values``` is a 2D numpy array with ```[range, azimuth]``` pairs (in meters and radians, respectively) corresponding to each of the four corners, in the same order as ```corner_indices```.

### Example Script
The [detect_actag.py](https://bitbucket.org/frostlab/actag/src/master/actag_detection/example_scripts/detect_actag.py) script in the [example_scripts](https://bitbucket.org/frostlab/actag/src/master/actag_detection/example_scripts/) folder gives an example of how to use the {class}`AcTag <actag.AcTag>` class to detect an AcTag. It also demonstrates how to parse the result and plot the information on the original image.

(markdown-header-detecting-actags-with-a-camera)=
## Detecting AcTags with a Camera

To detect an AcTag within a camera view, you'll first need to import your AcTag family into the [apriltag](https://github.com/AprilRobotics/apriltag) repository:

1. Download the [apriltag](https://github.com/AprilRobotics/apriltag) repository and follow the installation/build instructions found in the [README.md](https://github.com/AprilRobotics/apriltag/blob/master/README.md). NOTE: You may need to add ```sudo``` to some of the commands in order for them to work.
2. Find the C files generated for your AcTag family. These are located in the [actag_files_for_apriltag](https://bitbucket.org/frostlab/actag/src/master/actag_families/actag_files_for_apriltag/) directory under a folder with your family's name.
3. Copy the .c and .h files and save them in the main directory of the [apriltag](https://github.com/AprilRobotics/apriltag) repository.
4. Find the [apriltag_pywrap.c](https://github.com/AprilRobotics/apriltag/blob/master/apriltag_pywrap.c) file in the [apriltag](https://github.com/AprilRobotics/apriltag) repository, and open it.
5. Add an include statement for the .h file you just copied into the [apriltag](https://github.com/AprilRobotics/apriltag) repository. For example, if my tag family's name was "AcTag24h10", my .h file would be named "tagAcTag24h10.h", and I would include the following line into the [apriltag_pywrap.c](https://github.com/AprilRobotics/apriltag/blob/master/apriltag_pywrap.c) file:

```
#include "tagAcTag24h10.h"
```

6. Find the following #define statement in the [apriltag_pywrap.c](https://github.com/AprilRobotics/apriltag/blob/master/apriltag_pywrap.c) file:

```
#define SUPPORTED_TAG_FAMILIES(_)
    _(tag9h2)                               \
    _(tag36h10)                             \
    _(tag36h11)                             \
    ...
```

7. Append a line with your tag family's name onto the end of this define. For example, if my tag family's name was ``AcTag24h10``, I would append the following line onto the end of the define:

```
    _(AcTag24h10)                           \
```

8. Rebuild the [apriltag](https://github.com/AprilRobotics/apriltag) repository with the instructions found in their [README.md](https://github.com/AprilRobotics/apriltag/blob/master/README.md).

Now that your AcTag family is imported into the [apriltag](https://github.com/AprilRobotics/apriltag) repository, you are ready to detect AcTags with the ```apriltag``` class. The ```apriltag``` class takes a camera image as input, and returns a list of all the detected tags. Before you give your camera image to the ```apriltag``` class, you'll need to convert the image to greyscale and invert it. This will make the AcTag a valid AprilTag. See the [AprilTag User Guide](https://github.com/AprilRobotics/apriltag/wiki/AprilTag-User-Guide) repository for information on how to call the ```apriltag``` class in Python, C, Matlab, or Julia.

### Example Script
The [detect_actag_camera.py](https://bitbucket.org/frostlab/actag/src/master/actag_detection/example_scripts/detect_actag_camera.py) script in the [example_scripts](https://bitbucket.org/frostlab/actag/src/master/actag_detection/example_scripts/) folder gives an example of how to use the ```apriltag``` class to detect an AcTag in Python.