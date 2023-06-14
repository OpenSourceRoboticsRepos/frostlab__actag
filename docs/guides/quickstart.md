# Quickstart

[AcTag](../index.md) is a library for detecting and decoding AcTags in sonar and camera imagery. This guide will walk you through the process of installing [AcTag](../index.md) and detecting AcTags in sonar imagery.

## Installation

First, install the following dependencies if you do not already have them:
- [Python 3.9 or higher](https://www.python.org/downloads/)
- [pip](https://pip.pypa.io/en/stable/getting-started/)

Run the following command to download the latest version of [AcTag](https://bitbucket.org/frostlab/actag/src/master/):
```
pip install actag
```

## Usage

An example sonar image with an AcTag can be seen below. In this tutorial, we will demonstrate how to detect this AcTag.

<img src="../../example_scripts/exampleSonarImage.png" alt="Example Sonar Image with an Actag.">

Make a new python file and import the ``actag`` module:

```python
import actag
```

Next, initalize the {class}`AcTag <actag.AcTag>` class:

```python
detector = actag.AcTag(min_range=0.1, max_range=1.5, horizontal_aperture=1.0472, 
                       tag_family="AcTag24h10", tag_size=0.130628571428644, 
                       quads_random_seed=123456)
```

You will need to specify certain parameters of the sonar used to capture the image, including the minimum range, maximum range, and horizontal aperature. You will also need to specify information about the [AcTag family](actag_families.md), which represents the group of tags to which the pictured tag belongs. Finally, you will need to specify the size of the inner square of the physical AcTag in meters. See the {class}`AcTag <actag.AcTag>` class for more information on these parameters. 

Because we have provided this image, we have already included the values for each of the required parameters. Our sonar was operating with a minimum range of ``0.1`` meters, and a maximum range of ``1.5`` meters. It used a horizontal aperature of 60 degrees, which corresponds to ``1.0472`` radians. The AcTag seen in the image is Tag #0 of the ``AcTag24h10`` family, and the size of the inner square of the tag is 3/7ths of a foot, or about ``0.1306`` meters. In this example, we also set ``quads_random_seed`` to a specified value so that we get the same random numbers, and same results, each time. However, this is not required, and by default, ``quads_random_seed`` is set to ``None`` for random results.

Next, [download](https://bitbucket.org/frostlab/actag/src/master/example_scripts/exampleSonarImage.png) the sonar image onto your computer and put it in the same folder as your python code. Then, use the following code to load the sonar image and pass it as a parameter to the {meth}`run_detection <actag.AcTag.run_detection>` method:

```python
import cv2 # This library should have automatically downloaded when you ran "pip install actag"

my_sonar_image = cv2.imread("exampleSonarImage.png")
detected_tags = detector.run_detection(my_sonar_image)
```

Great! We've successfully run our image through the AcTag algorithm. Let's take a look at the ``detected_tags`` variable by running ```print(detected_tags)``` to see if we detected anything...

```
[[0, array([[145, 315],
       [113, 339],
       [103, 280],
       [133, 244]]), array([[ 1.06060606, -0.00930468],
       [ 1.15757576, -0.04990695],
       [ 1.18787879,  0.04990695],
       [ 1.0969697 ,  0.11081034]])]]
```

Looks like we did! The ``detected_tags`` variable is a list of lists, where each inner list is a successfully detected tag. Let's strip away the outer list to look at the individual tag we detected:

```
[0, array([[145, 315],
       [113, 339],
       [103, 280],
       [133, 244]]), array([[ 1.06060606, -0.00930468],
       [ 1.15757576, -0.04990695],
       [ 1.18787879,  0.04990695],
       [ 1.0969697 ,  0.11081034]])]
```

This list has three enteries in it. The first entry is the tag ID, the second entry is the pixel coordinates of the tag corners, and the third entry is the range and azimuth coordinates of the tag corners relative to the sonar. The above information can be formatted as follows:

```
Tag ID:  0
Corner Locations: 
 [[145 315]
 [113 339]
 [103 280]
 [133 244]]
Corner Range & Azimuth Locations: 
 [[ 1.06060606 -0.00930468]
 [ 1.15757576 -0.04990695]
 [ 1.18787879  0.04990695]
 [ 1.0969697   0.11081034]]
```

If we take the tag corner locations and [plot them](./actag_detection.md#example-script) onto the original image, we'll get something like this:

<img src="../../actag_families/image_files/example_images/ExampleSonarImageDetected.png" alt="Example Sonar Image with the AcTag corners shown.">

### Quickstart Code Block

Here is all of the above code, consolidated into one code block for convenience:
       
```python
import actag
import cv2

detector = actag.AcTag(min_range=0.1, max_range=1.5, horizontal_aperture=1.0472, 
                       tag_family="AcTag24h10", tag_size=0.130628571428644, 
                       quads_random_seed=123456)
my_sonar_image = cv2.imread("exampleSonarImage.png")
detected_tags = detector.run_detection(my_sonar_image)

print(detected_tags)
```

## Next Steps

Congratulations! You've successfully detected an AcTag. If you want more detail into the process of detecting Actags in a camera or a sonar, see [Detecting AcTags](./actag_detection.md). If you want to see information on the provided AcTag families, or to learn how to generate your own, see [Picking an AcTag Family](./actag_families.md). If you want to start capturing imagery of AcTags in your own environment, see [Constructing AcTags](actag_construction.md) and [Using AcTags](actag_usage.md). Finally, if you are interested in altering the source code or contributing to the AcTag repository, please refer to [Developing AcTag](developing.md).