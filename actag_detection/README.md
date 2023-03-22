# Actag Detection

*NOTE: This open source library is currently a work in progress. The code is written for Python 3.10 and up, and is ready to be used. However, documentation, licensing, examples, and tests are currently a work in progress.*

All that is necessary is to initialize an AcTag object (the class is defined in actag.py) and call the run_detection() function, with a valid sonar image as the argument.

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
| quads_rng | np.random.Generator | np.random.default_rng() |
quads_points_per_line_ratio: float=0.1,
quads_dist_for_inlier: float=2.5,
quads_desired_inlier_ratio: float=0.85,
quads_required_inlier_ratio: float=0.8,
quads_parallel_threshold: float = 0.9,
decoding_num_bit_corrections: int = 4