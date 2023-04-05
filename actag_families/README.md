# AcTag Families

The [actag_families](https://bitbucket.org/frostlab/actag/src/master/actag_families/) module includes pre-generated AcTag families for use with the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module and the [apriltag](https://github.com/AprilRobotics/apriltag) repository. 
In addition, this module allows you to generate your own custom AcTag families. 

An AcTag is a opti-acoustic fiducial marker that can be detected in a camera and a sonar. 
Each tag contains a center region of white pixels, surrounded by a black square of pixels. Surrounding the outer edge is a set of data bits that compose a single pixel-wide square. The image below illustrates an AcTag, where each pixel is labeled with either 'd' for data bit, 'k' for black bit, or 'w' for white bit:

![Alt text](/actag_families/image_files/example_images/AcTagPixelLayout.png "The layout string for a 24 data bit tag family overlaid onto an example tag.")

An AcTag family consists of multiple AcTags, each with a unique layout of data bits and tag IDs. 
The data bits allow the tag id of each tag to be decoded, and differentiates each individual tag from other tags in the family. 
For example, below is the entirety of the AcTag24h8 family, which contains 45 AcTags. 
The tag in the top-left corner has a tag id of #0, followed by tag #1 to its right, and so on:

![Alt text](/actag_families/image_files/example_images/AcTag24h8FamilyMosaic.png "All tags in the AcTag24h8 family.")

The number of data bits in an AcTag family can be specified, as well as the minimum hamming distance between all of the tags in a family. 
The name of the AcTag family will depend on the value of these parameters. 
For example, an AcTag family with a data bit value of 24 and a minimum hamming distance value of 10 would be called "AcTag24h10". 

If you want to use an included AcTag family, see the following [Included AcTag families](#markdown-header-included-actag-families) section. 
If you want to generate your own custom AcTag families, see the [Generating Custom AcTag Families](#markdown-header-generating-custom-actag-families) section further below.

## Included AcTag Families

This repository comes with four AcTag families included and ready to use with the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module. These are:

* AcTag24h4 with 2591 tags
* AcTag24h6 with 453 tags
* AcTag24h8 with 45 tags
* AcTag24h10 with 7 tags

To see images of the tags in these families, please refer to the [images_files](https://bitbucket.org/frostlab/actag/src/master/actag_families/image_files/) folder. 
For information on detecting these families in sonar imagery, see the README.md in the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module. 
For information on detecting these families in camera imagery with the apriltag detector, please see the [Using AcTag Families With Apriltag](#markdown-header-using-actag-families-with-apriltag) section down below.

## Generating Custom AcTag families

### Prerequisites

All instructions provided are for use with a Linux OS.

First, update all of your packages with the following command:

```sudo apt update``` 

You will need to have the following packages installed on your system in order to generate custom AcTag families. Note that the setup provided here has only been tested on Ubuntu 20.04. You may need to install further libraries depending on your system:

* ant: ```sudo apt install -y ant```
* default-jdk: ```sudo apt install -y default-jdk```

### How to Generate Custom AcTag Families

To generate your desired AcTag family, run the following command: 

```
./generateAcTags.sh -d dataBits -h minimumHammingDistance [-i]
```

The parameters are as follows:

* Data Bits: The number of data bits for this tag family. This value must be equal to i*4, where i is an integer >= 4. A higher number of data bits correlates with:
    * A larger number of tags in the family.
    * Less false positive detections.
    * Less true positive detections as a result of smaller data bits.
    * A higher possible minimum hamming distance.

* Minimum Hamming Distance: The minimum number of data bits that can be flipped to find another tag in the family. This value must be an integer >= 1. The number of bit corrections allowed during AprilTag or AcTag detection can be specified by the user, but it must be less than half of the minimum hamming distance. Therefore, a higher minimum hamming distance allows for more bit corrections. A higher number of bit corrections correlates with:
    * Significantly more true positive detections.
    * Slightly more false positive detections.

* i: If set, this will generate image files for the specified family into the [image_files](https://bitbucket.org/frostlab/actag/src/master/actag_families/image_files/) folder. Note: If you are using WSL, this will not work unless you have a display server like XLaunch running.

When the generation script terminates, your new custom AcTag family will be ready to use with the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module. For more information on detecting your AcTag families in sonar imagery, please see the README.md in the aforementioned module. For information on detecting these families in camera imagery with the apriltag detector, please see the [Using AcTag Families With Apriltag](#markdown-header-using-actag-families-with-apriltag) section down below.

Images of AcTags generated will be very small, so if you want them bigger, you'll need to rescale them. To do so, you may use the following command: 
 
```
$ convert <small_marker>.png -scale <scale_chosen_in_percent>% <big_marker>.png
```

### Example Usage:

To generate the AcTag24h10 family:
```
$ sh generateAcTags.sh -d 24 -h 10
```

To generate an AcTag family with 16 data bits and a minimum hamming distance of 7:
```
$ sh generateAcTags.sh -d 16 -h 7
```

To generate the AcTag28h6 family with the corresponding images:
```
$ sh generateAcTags.sh -d 28 -h 6 -i
```

## Using AcTag Families With Apriltag

There are a few steps needed in order to incorporate an AcTag family with the [apriltag](https://github.com/AprilRobotics/apriltag) repository:

1. Download the [apriltag](https://github.com/AprilRobotics/apriltag) repository and follow the installation instructions found in the [README.md](https://github.com/AprilRobotics/apriltag/blob/master/README.md).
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

Now the AcTag family will be ready to use with the [apriltag](https://github.com/AprilRobotics/apriltag) repository. In order to detect your AcTag family with apriltag, please see the README.md in the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module.
    