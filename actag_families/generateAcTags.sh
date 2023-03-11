#!/bin/bash

# Function to finish the AcTag family generation
function finish_generation() {
    ant
    if [ -f "src/april/tag/${tagFamilyName}.java" ]; # Only run generation if a tag family file was generated
    then
        mkdir actag_files_for_apriltag/;
        mkdir actag_files_for_apriltag/$tagFamilyName/;
        java -cp april.jar april.tag.TagToC april.tag.$tagFamilyName ./actag_files_for_apriltag/$tagFamilyName/
        rm src/april/tag/${tagFamilyName}.java
        mv src/april/tag/${tagFamilyName}Sonar.java src/april/tag/${tagFamilyName}.java
        tagFamilyNameSonar="${tagFamilyName}Sonar"
        sed -i "s/${tagFamilyNameSonar}/${tagFamilyName}/g" src/april/tag/${tagFamilyName}.java

        # Generate images if flag is set
        if $generateimages
        then
            java -cp april.jar april.tag.GenerateTags april.tag.$tagFamilyName ./image_files/$tagFamilyName/
        fi

        echo "Tag Family $tagFamilyName Finished!"
        exit
    else 
        echo ""
        echo "AcTag family generation failed: Generator wasn't run long enough to generate a partial AcTag family."
        exit
    fi
}

# Get command line arguments and set default parameters
databits=
minimumhammingdistance=
generateimages=false
while getopts d:h:i flag; do
    case "${flag}" in
        d) databits=${OPTARG};;
        h) minimumhammingdistance=${OPTARG};;
        i) generateimages=true;;
        :) echo "Missing option argument for -$OPTARG" >&2; exit 1;;
    esac
done

# Determine the tag family name
tagFamilyName="AcTag${databits}h$minimumhammingdistance";

# Output chosen parameters and the tag family name
echo ""
echo "===== Generating AcTag Family ====="
echo "Desired Data Bits: $databits";
echo "Minimum Hamming Distance: $minimumhammingdistance";
echo "Generate Image Files: $generateimages";
echo "Tag Family Name: $tagFamilyName";
echo "==================================="
echo ""

# Finish processing if interrupted prematurely
trap "finish_generation" INT;

# Check to see if family is already generated
if [ -f "src/april/tag/${tagFamilyName}.java" ];
then
    ant
    echo ""
    echo "${tagFamilyName}.java already generated..."
    echo "Delete the src/april/tag/${tagFamilyName}.java if you want to regenerate it"

    # Check if the c and h files are generated, and generated them if not
    if [ -f "actag_files_for_apriltag/${tagFamilyName}/tag${tagFamilyName}.c" ];
    then
        echo "C files already generated..."
    else
        echo "Generating C files..."
        mkdir actag_files_for_apriltag/;
        mkdir actag_files_for_apriltag/$tagFamilyName/;
        java -cp april.jar april.tag.TagToC april.tag.$tagFamilyName ./actag_files_for_apriltag/$tagFamilyName/
    fi

    # Check if they want to generate the images... if so, do it
    if $generateimages
    then
        echo "Generating ${tagFamilyName} images..."
        java -cp april.jar april.tag.GenerateTags april.tag.$tagFamilyName ./image_files/$tagFamilyName/
    fi
    echo "Tag Family $tagFamilyName Finished!"
    exit
fi

# Generate the families
mkdir build/;
ant 
java -cp april.jar april.tag.TagFamilyGenerator $databits $minimumhammingdistance
if (( $? == 0 )); # Only finish generation if the TagFamilyGenerator didn't throw an error
then
    finish_generation
else
    echo ""
    echo "AcTag family generation failed: See previous error"
fi