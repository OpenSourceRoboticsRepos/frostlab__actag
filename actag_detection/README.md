# Actag Detection

*NOTE: This section is a work in progress.*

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