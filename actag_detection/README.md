# Actag Detection

*NOTE: This open source library is currently a work in progress. The code is written for Python 3.10 and up, and is ready to be used. However, documentation, licensing, examples, and tests are currently a work in progress.*

![Alt text](../actag_families/image_files/example_images/InputImage.png "Example image")

Once an AcTag has been captured in a sonar image, as shown in the image above, the AcTag class can be used to detect it. It will determine the tag ID, the corner locations in the sonar image, and the corner locations relative to the sonar in range and azimuth.

![Alt text](../actag_families/image_files/example_images/ResultImage.png "Example image")

## Basic Usage Instructions

1. Import the AcTag detector class with ```from actag import AcTag```
2. Initialize an AcTag object, for example: ```detector = AcTag(*[param_list])```
3. Run the detection algorithm on a sonar image, for example: ```detected_tags = detector.run_detection(my_sonar_image)```
	* Note that the sonar image should be a 2D numpy array with the format: 
	```
	[[(0, 0),  ...,  (0, -1)],			[[(max_range, max_azimuth), ..., (max_range, min_azimuth)],
	 [ ...,    ...,    ...  ],    ->     [         ...,             ...,            ...,         ],
	 [(-1, 0), ..., (-1, -1)]]			 [(min_range, max_azimuth), ..., (min_range, min_azimuth)]]
	```
4. Parse the results
	* ```detected_tags``` will be a list of the form ```[tag_id, corner_indices, range_and_azimuth_values]``` where ```tag_id``` is an integer value indicating the tag ID in the specified tag family, ```corner_indices``` is a 2D numpy array containing the row and column values for each of the four corners of the tag with the top-left tag corner first, followed by top-right, and around in a clockwise fashion, and ```range_and_azimuth_values``` is a 2D numpy array with the range and azimuth values corresponding to each of the four corners, in the same order as ```corner_indices```.

## AcTag class parameters

```
actagDetector = AcTag(min_range=0.1, max_range=5, horizontal_aperture=60,
                          vertical_aperture=12, tag_family="AcTag24h10", tag_size=0.130628571428644)
```

Below are the parameters for the AcTag class:

| Parameter | Type | Default Value | Explanation |
|-----------|----------|---------------|-------------|
| min_range | float | N/A | The minimum range setting on the sonar used to capture this image. |
| max_range | float | N/A | The maximum range setting on the sonar used to capture this image. |
| horizontal_aperature | float | N/A | The horizontal aperature setting on the sonar used to capture this image. This should be in degrees rather than radians. |
| vertical_aperature | float | N/A | The vertical aperature setting (in degrees) on the sonar used to capture this image. |
| tag_family | str | N/A | The name of the AcTag family that should be detected. See the [actag_families](https://bitbucket.org/frostlab/actag/src/master/actag_families/) module for more information. |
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
| quads_rng | np.random.Generator | np.random.default_rng() | The NumPy random generator class used to pick random line segments for quad fitting. |
| quads_points_per_line_ratio | float | 0.1 | The ratio of the number of points within a contour to use for each line fit. |
| quads_dist_for_inlier | float | 2.5 | The distance threshold for a point to be considered an inlier. |
| quads_desired_inlier_ratio | float | 0.85 |  The desired ratio of inliers within the total number of points. |
| quads_required_inlier_ratio | float | 0.8 |  The required ratio of inliers within the total number of points to successfully fit a quadrilateral. |
| quads_parallel_threshold | float | 0.9 | Value used for determining whether or not two lines are parallel, when checking if the quad is a parallelogram. |
| decoding_num_bit_corrections | int | 4 | The number of bit corrections allowed during the coding process. |