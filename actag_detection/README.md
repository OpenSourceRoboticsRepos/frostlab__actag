# Actag Detection

*NOTE: This open source library is currently a work in progress. The code is written for Python 3.9 and up, and is ready to be used. However, documentation, licensing, examples, and tests are currently a work in progress.*

![Alt text](../actag_families/image_files/example_images/BadgeFigureJustDetection.png "AcTags detected by a camera and a sonar.")

AcTags are fiducial markers that can be detected through both light and sound. Detection through light is achieved by taking advantage of the contrast between the dark acoustic foam and the light aluminum surface, which enables an AcTag to be seen by a camera. Detection through sound, on the other hand, is accomplished by the contrast of the scattering effects between rough and smooth surfaces. The rough surface of the acoustic foam generates high intensity returns even when the AcTag is not perpendicular to the sound wave. However, the smooth aluminum surface only reflects high intensities when it is perpendicular to the sonar, thus producing regions of light and dark pixels in the sonar that allow the AcTag to be detected.

The [apriltag](https://github.com/AprilRobotics/apriltag) repository and this [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module can be used to detect AcTags in a camera and sonar, respectively. To detect an AcTag in a sonar view, see the [Detecting AcTags with a Sonar](#markdown-header-detecting-actags-with-a-sonar) section below for information. To detect AcTags in a camera view, see the [Detecting AcTags with a Camera](#markdown-header-detecting-actags-with-a-camera) section below for information.


## Detecting AcTags with a Sonar

![Alt text](../actag_families/image_files/example_images/ResultImage.png "AcTag detected by a sonar.")

To use this library, you will need to have Python 3.9+ installed. Before detecting AcTags with the AcTag class, install any necessary dependencies with the following command:

```
pip install -r requirements.txt
```

Once an AcTag has been captured in a sonar image, you can use the ```AcTag``` class to detect it. The AcTag class takes a sonar image as input, and returns a list of all the detected tags. For each tag, the tag id, corner indices, and corner range and azimuth values will be returned. Follow the steps below to use the AcTag class:

1. Import the AcTag detector class:
```
from actag import AcTag
```

2. Initialize an AcTag object. See the [AcTag class parameters](#markdown-header-detecting-actag-class-parameters) section for information on the parameters. For example: 
```
actagDetector = AcTag(min_range=0.1, max_range=1.5, horizontal_aperture=1.0472, 
                      vertical_aperture=0.20944, tag_family="AcTag24h10", 
                      tag_size=0.130628571428644, median_filter_kernel_radius=4, 
                      adaptive_threshold_kernel_radius=8, adaptive_threshold_offset=1)
```

3. Run the detection algorithm on a sonar image, for example: 
```
detected_tags = detector.run_detection(my_sonar_image)
```
Note that the sonar image should be a 2D numpy array with the format: 
```
[[(0, 0),  ...,  (0, -1)],			 [[(max_range, max_azimuth), ..., (max_range, min_azimuth)],
[    ...,  ...,    ...  ],    ->      [         ...,             ...,            ...,         ],
[(-1, 0),  ..., (-1, -1)]]			  [(min_range, max_azimuth), ..., (min_range, min_azimuth)]]
```
You can also run the detection algorithm with a visualization of each step using the following command:
```
detected_tags = detector.visualize_detection(my_sonar_image)
```

4. Parse the results.  ```detected_tags``` will be a list of each of the detected tags. Each detected tag will be an array of the form ```[tag_id, corner_indices, range_and_azimuth_values]``` where ```tag_id``` is an integer value indicating the tag ID in the specified tag family, ```corner_indices``` is a 2D numpy array containing the row and column values for each of the four corners of the tag with the top-left tag corner first, followed by top-right, and around in a clockwise fashion, and ```range_and_azimuth_values``` is a 2D numpy array with the range (in meters) and azimuth (in radians) values corresponding to each of the four corners, in the same order as ```corner_indices```.

### Example Script
The [detect_actag.py](https://bitbucket.org/frostlab/actag/src/master/actag_detection/example_scripts/detect_actag.py) script in the [example_scripts](https://bitbucket.org/frostlab/actag/src/master/actag_detection/example_scripts/) folder gives an example of how to use the AcTag class to detect an AcTag. It also demonstrates how to parse the result and plot the information on the original image.

### AcTag class parameters

Below are the parameters for the AcTag class:

| Parameter | Type | Default Value| Explanation |
|-----------|------|--------|-------------|
| min_range | float | N/A | The minimum range setting on the sonar used to capture this image. |
| max_range | float | N/A | The maximum range setting on the sonar used to capture this image. |
| horizontal_aperature | float | N/A | The horizontal aperature setting (in radians) on the sonar used to capture this image.  |
| vertical_aperature | float | N/A | The vertical aperature setting (in radians) on the sonar used to capture this image. |
| tag_family | str | N/A | The name of a AcTag family found in the actag_families/generated_families folder, or the path to a valid AcTag family file. See the [actag_families](https://bitbucket.org/frostlab/actag/src/master/actag_families/) module for more information. |
| tag_size | float | N/A | The length of the inner square of white data bits in meters. |
| median_filter_kernel_radius | int | N/A | The neighborhood radius for the median filter. |
| adaptive_threshold_kernel_radius | int | N/A | The neighborhood radius for the adaptive threshold. |
| adaptive_threshold_offset | float | N/A | The offset value for the adaptive threshold |
| contours_tag_size_tolerance | float | 0.2 | The error tolerance for contours bigger than the tag_size. Contours with an x or y length longer than ```tag_size * (1 + contours_tag_size_tolerance)``` will be rejected. |
| contours_tag_area_tolerance | float | 0.2 | The error tolerance for contours outside the range of expected tag areas. Contours with an area outside of the tolerances will be rejected.
| contours_min_tag_area_ratio|float|0.1| Determines the minimum expected tag area, as ```max_expected_area * contours_min_tag_area_ratio``` |
| contours_reject_black_shapes | bool | True | Determines whether the contour rejection algorithm should reject edges that contours that go from white to black. When true, this will reject contours that can't be the inner quadrilateral of an AcTag.
| contours_reject_white_shapes | bool | False | Determines whether the contour rejection algorithm should reject edges that contours that go from black to white. When false, this won't reject contours that can be the inner quadrilateral of an AcTag.
| contours_reject_by_tag_size | bool | True | If true, will reject contours outside of the tag_size error tolerances. |
| contours_reject_by_area | bool | True | If true, will reject contours outside of the tag area error tolerances. |
| quads_random_seed | int or None | None | If specified, the discrete uniform random number generator will be seeded with this value. If not specified, the random number generator will have a random seed, leading to new values each time it is run. |
| quads_points_per_line_ratio | float | 0.1 | The ratio of the number of points within a contour to use for each line fit. |
| quads_dist_for_inlier | float | 2.5 | The distance threshold for a point to be considered an inlier. |
| quads_desired_inlier_ratio | float | 0.85 |  The desired ratio of inliers within the total number of points. |
| quads_required_inlier_ratio | float | 0.8 |  The required ratio of inliers within the total number of points to successfully fit a quadrilateral. |
| quads_parallel_threshold | float | 0.9 | Value used for determining whether or not two lines are parallel, when checking if the quad is a parallelogram. |
| quads_use_same_random_vals | bool | False | This is used for testing purposes. If set to True, the random numbers used by the Rust and Python functions will be the same.  |
| quads_starting_roll_val | int | 123456 | The starting roll value used for when 'quads_use_same_random_vals' is set to True. |
| decoding_num_bit_corrections | int | 4 | The number of bit corrections allowed during the coding process. |
| use_optimized_rust_code | bool | True | If true, will use the optimized Rust code, which runs significantly faster. If false, will use the Python code. |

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

7. Append a line with your tag family's name onto the end of this define. For example, if my tag family's name was "AcTag24h10", I would append the following line onto the end of the define:

```
    _(AcTag24h10)                           \
```

8. Rebuild the [apriltag](https://github.com/AprilRobotics/apriltag) repository with the instructions found in their [README.md](https://github.com/AprilRobotics/apriltag/blob/master/README.md).

Now that your AcTag family is imported into the [apriltag](https://github.com/AprilRobotics/apriltag) repository, you are ready to detect AcTags with the ```apriltag``` class. The ```apriltag``` class takes a camera image as input, and returns a list of all the detected tags. Before you give your camera image to the ```apriltag``` class, you'll need to convert the image to greyscale and invert it. This will make the AcTag a valid AprilTag. See the [AprilTag User Guide](https://github.com/AprilRobotics/apriltag/wiki/AprilTag-User-Guide) repository for information on how to call the ```apriltag``` class in Python, C, Matlab, or Julia.

### Example Script
The [detect_actag_camera.py](https://bitbucket.org/frostlab/actag/src/master/actag_detection/example_scripts/detect_actag_camera.py) script in the [example_scripts](https://bitbucket.org/frostlab/actag/src/master/actag_detection/example_scripts/) folder gives an example of how to use the apriltag class to detect an AcTag in Python.