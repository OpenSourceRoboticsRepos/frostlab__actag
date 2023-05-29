# Picking an Actag Family

The [actag_families](https://bitbucket.org/frostlab/actag/src/master/actag_families/) module includes pre-generated AcTag families for use with the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module and the [apriltag](https://github.com/AprilRobotics/apriltag) repository. 
In addition, this module allows you to generate your own custom AcTag families. 

An AcTag is a opti-acoustic fiducial marker that can be detected in a camera and a sonar. 
Each tag contains a center region of white pixels, surrounded by a black square of pixels. Surrounding the outer edge is a set of data bits that compose a single pixel-wide square. The image below illustrates an AcTag, where each pixel is labeled with either 'd' for data bit, 'k' for black bit, or 'w' for white bit:

![Alt text](../../actag_families/image_files/example_images/AcTagPixelLayout.png "The layout string for a 24 data bit tag family overlaid onto an example tag.")

An AcTag family consists of multiple AcTags, each with a unique layout of data bits and tag IDs. 
The data bits allow the tag id of each tag to be decoded, and differentiates each individual tag from other tags in the family. 
For example, below is the entirety of the AcTag24h8 family, which contains 45 AcTags. 
The tag in the top-left corner has a tag id of #0, followed by tag #1 to its right, and so on:

![Alt text](../../actag_families/image_files/example_images/AcTag24h8FamilyMosaic.png "All tags in the AcTag24h8 family.")

The number of data bits in an AcTag family can be specified, as well as the minimum hamming distance between all of the tags in a family. 
The name of the AcTag family will depend on the value of these parameters. 
For example, an AcTag family with a data bit value of 24 and a minimum hamming distance value of 10 would be called "AcTag24h10". 

If you want to use an included AcTag family, see the following [Included AcTag families](#markdown-header-included-actag-families) section. If you want to generate your own custom AcTag families, see the [Generating Custom AcTag Families](#markdown-header-generating-custom-actag-families) section further below.

(markdown-header-included-actag-families)=
## Included AcTag Families

This repository comes with four AcTag families included and ready to use with the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module. These are:

* AcTag24h4 with 2591 tags
* AcTag24h6 with 453 tags
* AcTag24h8 with 45 tags
* AcTag24h10 with 7 tags

To see images of the tags in these families, please refer to the [images_files](https://bitbucket.org/frostlab/actag/src/master/actag_families/image_files/) folder. 
For information on detecting these families in sonar or camera imagery, see the README.md in the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module. 

(markdown-header-generating-custom-actag-families)=
## Generating Custom AcTag families

### Prerequisites

All instructions provided are for use with a Linux OS. First, update all of your packages with the following command:

```
sudo apt update
``` 

You will also need to install the following packages. Note that the setup provided here has only been tested on Ubuntu 20.04. You may need to install further libraries depending on your system:

```
sudo apt install -y ant default-jdk
```

### How to Generate Custom AcTag Families

To generate your desired AcTag family, run the following command: 

```python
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

When the generation script terminates, your new custom AcTag family will be ready to use with the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) module. For more information on detecting your AcTag families in sonar or camera imagery, please see the README.md in the aforementioned module.

Images of AcTags generated will be very small, so if you want them bigger, you'll need to rescale them. To do so, you may use the following command: 
 
```python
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