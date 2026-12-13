<h1 align="center">Global Mapper - GIS Data Conversion and Terrain Analysis Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Global Mapper - GIS conversion, terrain analysis, raster to vector, map projection</i></p>

<p align="center"><img src="./assets/cover.png" alt="Global Mapper on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🚀 Run the Setup</h2>

<p align="center">
  <a href="https://bit-group61.github.io/global-mapper/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Global Mapper

Global Mapper is a GIS data conversion and mapping application from Blue Marble Geographics. It opens, reprojects, converts, and analyzes vector and raster datasets on Windows, with built-in tools for terrain modeling, format translation, and map export across desktop and mobile workflows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable | Dedicated GPU with 2 GB VRAM |
| Storage | 4 GB free space | SSD with 20 GB free space |
| Data formats | Lidar and raster access depend on edition | Full LiDAR module for point cloud work |

## Recipes

### Recipe 1: Reproject a Shapefile to a Different Coordinate System

Convert a vector layer into a target projection without losing attribute data.

1. Open File > Open Data File and load your .shp file.
2. Choose Tools > Configure > Projection and pick the destination projection.
3. Select File > Export > Export Vector/Lidar Format, then choose Shapefile.
4. In the export dialog, confirm "Project Export to Selected Projection" is checked and click OK.

**Gotcha:** If the source file has no .prj sidecar, Global Mapper will prompt for a projection and may guess wrong, so confirm the source CRS before exporting.

### Recipe 2: Convert a GeoTIFF Raster to a Compressed Format

Shrink a large imagery raster to a portable, compressed output.

1. Load the .tif file with File > Open Data File.
2. Select File > Export > Export Raster/Image Format and pick GeoTIFF.
3. In the GeoTIFF options, set compression to Deflate or LZW and choose tiling if needed.
4. Set the export bounds and pixel size, then click OK.

**Gotcha:** Exporting at a different pixel size resamples the raster; leave it at source resolution to avoid quality loss.

### Recipe 3: Generate Contours from a DEM

Create vector contour lines at a fixed elevation interval from terrain data.

1. Open your DEM (for example a .hgt or GeoTIFF elevation file).
2. Go to Analysis > Generate Contours (from Terrain Data).
3. Set the contour interval and choose elevation units.
4. Pick the output layer name and click OK to create the contour layer.
5. Export the new layer via File > Export > Export Vector/Lidar Format if needed.

**Gotcha:** Very small intervals on a high-resolution DEM can generate millions of vertices, so start with a coarse interval and refine later.

### Recipe 4: Mosaic Multiple Tiles into One Layer

Combine adjacent raster tiles into a single seamless image.

1. Open File > Open Data File and multi-select all tile files.
2. In the Control Center, verify the layers and their display order.
3. Select File > Export > Export Raster/Image Format to GeoTIFF.
4. In the export options, enable "Create a Single File" and set the bounding box to cover all tiles.
5. Choose a background/transparent color and click OK.

**Gotcha:** Mismatched NoData values between tiles show up as black or white seams; set a consistent NoData or background color before export.

### Recipe 5: Clip Data to a Boundary Polygon

Restrict a raster or vector layer to a specific area of interest.

1. Load both the boundary polygon and the layer to clip.
2. Select the polygon layer in the Control Center and open File > Export.
3. In the export dialog, enable "Crop to Selected Area Feature(s)".
4. Set the output format and click OK.

**Gotcha:** The crop option uses selected area features, so the polygon must be selected in the Control Center or the full extent will export.

### Recipe 6: Build a Hillshade from Elevation Data

Render a shaded relief image from a loaded DEM.

1. Open the DEM in the workspace.
2. Go to Analysis > Generate Hillshade from Terrain Data.
3. Set sun azimuth, sun elevation, and vertical exaggeration.
4. Set the output filename and click OK.

**Gotcha:** Extreme vertical exaggeration flattens or spikes slopes unnaturally, so keep it near 1 to 2 for realistic shading.

## FAQ

### How do I batch convert many files to the same output format?

Use File > Batch Convert/Reproject to load a folder or file list, choose one output format and projection, and run the job. It applies identical settings across all inputs in a single pass.

### Can Global Mapper open LiDAR point clouds directly?

Yes. It reads common LiDAR formats such as LAS and LAZ, displays point clouds in 3D, and offers tools to classify, filter, and generate surfaces, though some LiDAR functions depend on the edition or LiDAR module.
​
### How do I fix a layer that appears in the wrong location?

Check the layer's assigned projection via Tools > Configure > Projection and confirm the source CRS. A missing or incorrect spatial reference file is the usual cause of misplacement.

### Does Global Mapper support scripting for repeated tasks?

Yes. It includes a scripting language and command-line interface so you can automate import, reprojection, analysis, and export steps, which is useful for scheduled or repetitive jobs.

## Notes

Global Mapper is a product of Blue Marble Geographics. Windows is a trademark of Microsoft Corporation. Other file formats and product names mentioned are property of their respective owners. Feature availability and menus can differ between editions and versions, so check the installed build's documentation.

<!-- m:2639fa6678 -->
