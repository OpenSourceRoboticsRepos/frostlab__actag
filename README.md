# AcTag: Opti-Acoustic Fiducial Markers for Underwater Localization and Mapping

*NOTE: This open source library is currently a work in progress. The code is written for Python 3.10 and up, and is ready to be used. However, documentation, licensing, examples, and tests are currently a work in progress.*

<img src="./actag_families/image_files/example_images/AcTagExampleUsage.png" alt="Hovering Autonomous Underwater Vehicle (AUV) in water with an AcTag. Examples of acoustic and optical output of tag detection are also shown." width="400">

AcTag is a novel opti-acoustic fiducial marker that can be detected in both optical and acoustic images. When seen through an imaging sonar, AcTags provide the unique identification of four individual landmarks per tag, and provide relative range and azimuth values to each landmark. When seen with a camera, AcTags provide a valid 6-DOF pose estimate through the use of the [apriltag](https://github.com/AprilRobotics/apriltag) repository. In addition, AcTags are cheap, easy to manufacture, and can be easily detected with this open-source repository. Therefore, we believe that AcTag has significant potential to improve underwater robotic localization and mapping by enabling accurate tracking of objects in underwater environments.

<img src="./actag_families/image_files/example_images/AcTagFullLayout.png" alt="The physical and pixel layout of an AcTag." width="300">

Above, the physical and pixel layout of an AcTag are shown in (a) and (b), respectively. Physically, AcTags consist of a 1 mm aluminum face place with the tag ID pattern cut out of the metal, a 12 mm thick layer of acoustic foam to scatter sound waves, and a back plate of thick aluminum or ACM to provide structural integrity and weight. A physical AcTag is shown in (a). This design causes the pixel layout of the AcTag to appear within the views of an imaging sonar and a camera. 

The pixel layout of an AcTag consists of a center region of white pixels surrounded by a black square of pixels. The data bits then form a single pixel-wide square around the outer edge. An example AcTag with each of the pixels labeled is shown in (b); where ’d’ denotes a data bit, ’k’ a black bit, and ’w’ a white bit. This pixel layout allows for the AcTags to be detected and decoded by our [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) algorithm and the [apriltag](https://github.com/AprilRobotics/apriltag) repository.

This open-source repository contains everything needed to start using AcTags. Following the corresponding workflow in order to use AcTags:

1. Pick an AcTag family to use. You can use one of the included AcTag families, or generate your own custom AcTag family. See the [README.md](https://bitbucket.org/frostlab/actag/src/master/actag_families/README.md) in the [actag_families](https://bitbucket.org/frostlab/actag/src/master/actag_families/) folder for more information.

2. Build and construct physical AcTags. See the [Constructing Actags](#markdown-header-constructing-actags) section below for more information on assembling AcTags.

3. Detect AcTags with an imaging sonar or camera. See the [README.md](https://bitbucket.org/frostlab/actag/src/master/actag_detection/README.md) in the [actag_detection](https://bitbucket.org/frostlab/actag/src/master/actag_detection/) folder for more information.
 
## Constructing AcTags

*NOTE: This section is a work in progress.*

Once you've picked an AcTag family to use, you can now begin constructing physical AcTags. AcTags were designed to be cheap and easy to manufacture. Below is the AcTag Bill of Materials for a 1' tag and a 2' tag:

| Material | Unit Cost | Cost per 1' AcTag  | Cost per 2' AcTag  | Provider | Link |
| ----------------------------------------------------|------------|------------|------------------------|----------------------------------------------------------------------|
| 1 mm Aluminum Sheet (5052 or 6061) cut w/Tag Design | $30 Order Minimum | $10      | $45      | SendCutSend            | https://www.sendcutsend.com                                             |
| 1/2" Acoustic Foam                          | $10.98  | $3.66    | $14.66   | Sonic Barrier / Amazon   | https://www.amazon.com/Sonic-Barrier-Acoustic-Foam-PSA/dp/B0007XFBE0 |
| 1' by 1' Thick Aluminum ACM Sheet           | $6.92   | $6.92    | N/A      | Home Depot             | https://www.homedepot.com/p/Falken-Design-12-in-x-12-in-x-1-8-in-Thick-Aluminum-Composite-ACM-White-Sheet-Falken-Design-ACM-WT-1-8-1212/308670327 |
| 2' by 2' Thick Aluminum ACM Sheet         | $23.28  | N/A      | $23.28   | Home Depot             | https://www.homedepot.com/p/Falken-Design-24-in-x-24-in-x-1-8-in-Thick-Aluminum-Composite-ACM-Brushed-Silver-Sheet-Falken-Design-ACM-BR-S-1-8-2424/308670311 |
| #6 x 1 in. inch Metal Screws                | $1.38      | $0.60    | $1.20    | Home Depot             | https://www.homedepot.com/p/Everbilt-6-x-1-in-Phillips-Flat-Head-Zinc-Plated-Sheet-Metal-Screw-10-Pack-805421/204275312 |
| #6-32 Steel Cap Nuts                       | $1.97      | $0.32    | $0.64    | Home Depot             | https://www.homedepot.com/p/6-32-Zinc-Plated-Steel-Acorn-Cap-Nuts-25-Pack-9077023/310518794 |
| 1/2" Steel Spacers                         | $4.37       | $3.50    | $6.99    | Home Depot             | https://www.homedepot.com/p/Hillman-Seamless-Steel-Spacers-1-4-in-I-D-x-3-8-in-O-D-x-1-2-in-Length-880414/204726284 |

Note that all monetary values are in U.S. dollars. The specific products specified may only be available in the United States, so costs may vary depending on your region. The "Unit Cost" represents the cost of ordering a single unit, whereas the "Cost per 1' and 2' AcTags" represent the cost of manufacturing tags in bulk. Note that manufacturing a single tag (instead of bulk) will likely result in a higher cost, as there will be leftover unused materials. When manufacturing multiple 1' AcTags, the cost per tag is around $25, and when manufacturing multiple 2' AcTags, the cost per tag is around $94.50.

Use the AcTag BOM to buy the necessary materials for your AcTag. If a specific material is out-of-stock or not available in your region, feel free to find substitutes that fulfill the same specifications of the original product. To order the "1 mm Aluminum Sheet (5052 or 6061) cut w/Tag Design", you'll need to provide a .dxf file containing the shape of the black pixels on your AcTag. Use the [actag_families](https://bitbucket.org/frostlab/actag/src/master/actag_families/) module to generate the image files for your specific AcTag family, and then recreate the black tag face using CAD software. Export this file to .dxf format, and it will now be ready for cutting with [SendCutSend](https://www.sendcutsend.com). Below is an example of how an AcTag image file was converted to a .dxf file:

![An AcTag Image file to it's corresponding .dxf file](/actag_families/image_files/example_images/AcTagToDXFExample.png "An AcTag Image file to it's corresponding .dxf file."){width=300}

<img src="./actag_families/image_files/example_images/AcTagToDXFExample.png" alt="An AcTag Image file to it's corresponding .dxf file." width="300">

Once you have the materials, follow the instruction below to build your AcTag:

1. 