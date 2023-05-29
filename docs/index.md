# AcTag: Opti-Acoustic Fiducial Markers for Underwater Localization and Mapping

```{toctree}
:hidden:
:caption: Guides
guides/actag_families.md
guides/actag_construction.md
guides/actag_usage.md
guides/actag_detection.md
```

```{toctree}
:hidden:
:maxdepth: 4
:caption: Code Documentation
internal_documentation/actag_classes.md
internal_documentation/filtering.md
internal_documentation/adaptive_threshold.md
internal_documentation/contour_identification.md
internal_documentation/quad_fitting.md
internal_documentation/tag_decoding.md
internal_documentation/coding_standard.md
```

<img src="../actag_families/image_files/example_images/AcTagExampleUsage.png" alt="Hovering Autonomous Underwater Vehicle (AUV) in water with an AcTag. Examples of acoustic and optical output of tag detection are also shown.">

AcTag is a novel opti-acoustic fiducial marker that can be detected in both optical and acoustic images. When seen through an imaging sonar, AcTags provide the unique identification of four individual landmarks per tag, and provide relative range and azimuth values to each landmark. When seen with a camera, AcTags provide a valid 6-DOF pose estimate through the use of the [apriltag](https://github.com/AprilRobotics/apriltag) repository. In addition, AcTags are cheap, easy to manufacture, and can be easily detected with this open-source repository. Therefore, we believe that AcTag has significant potential to improve underwater robotic localization and mapping by enabling accurate tracking of objects in underwater environments.


Below, the physical and pixel layout of an AcTag are shown in (a) and (b), respectively. Physically, AcTags consist of a 1 mm aluminum face place with the tag ID pattern cut out of the metal, a 12 mm thick layer of acoustic foam to scatter sound waves, and a back plate of thick aluminum or ACM to provide structural integrity and weight. A physical AcTag is shown in (a). This design causes the pixel layout of the AcTag to appear within the views of an imaging sonar and a camera. 

<img src="../actag_families/image_files/example_images/AcTagFullLayout.png" alt="The physical and pixel layout of an AcTag.">

The pixel layout of an AcTag consists of a center region of white pixels surrounded by a black square of pixels. The data bits then form a single pixel-wide square around the outer edge. An example AcTag with each of the pixels labeled is shown in (b); where ’d’ denotes a data bit, ’k’ a black bit, and ’w’ a white bit. This pixel layout allows for the AcTags to be detected and decoded by our [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) algorithm and the [apriltag](https://github.com/AprilRobotics/apriltag) repository.

This open-source repository contains everything needed to start using AcTags. Following the corresponding workflow in order to use AcTags:

1. Pick an AcTag family to use. You can use one of the included AcTag families, or generate your own custom AcTag family. See the [README.md](https://bitbucket.org/frostlab/actag/src/master/actag_families/README.md) in the [actag_families](https://bitbucket.org/frostlab/actag/src/master/actag_families/) folder for more information.

2. Build and construct physical AcTags. See the [Constructing Actags](#markdown-header-constructing-actags) section below for more information on assembling AcTags.

3. Capture images and sonar output of AcTags underwater. See the [Using AcTags](#markdown-header-using-actags) section below for more information on the use of AcTags in the field.

4. Detect AcTags with an imaging sonar or camera. See the [README.md](https://bitbucket.org/frostlab/actag/src/master/actag_detection/README.md) in the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) folder for more information.
    * Note that Python versions of 3.9 or higher are required.