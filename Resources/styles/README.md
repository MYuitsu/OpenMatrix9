# Lamynus styles

`gem-defaults.lamstyle` contains six independently authored Lamynus gemstone presets;
`bezel-round.lamstyle`, `scallop-round.lamstyle`, `head-round.lamstyle` and
`prong-round.lamstyle` contain Lamynus round setting recipes, while
`oval-settings.lamstyle` contains Lamynus oval Bezel, Scallop and Head recipes.
They use the Lamynus gem-style schema and are not converted Matrix assets.
The gemstone presets are available in Load Style as well as Gem on Curve;
Load Style shows a gem thumbnail and stages the same attribute edit as a saved
user style. Each preset includes its builder parameters so its appearance does
not inherit the previous stone's crown, girdle or facet settings.
The application embeds these files at build time, so the built-in choices are
available in the installed application without a Matrix9 installation or a
runtime conversion step. This is currently a limited catalog, not a complete
replacement for all Matrix styles.

Locally converted Matrix styles are placed in `Resources/user-converted-styles/`.
That directory is ignored by Git and is not part of the distributed resources.
Offline conversion retains the source data and its provenance; changing its format
does not change the rights associated with that data. Converted builder styles
can be inspected. Applying them requires a separately implemented mapping to
the corresponding Lamynus builder; currently only a limited subset is supported.

New LAMSTYLE files contain a top-level `metadata` object. Its `container` is
`Lamynus Style`. Its `payload` is `gem_recipes` for a Lamynus recipe store,
including stores with imported recipe parameters, or `converted_matrix_mss`
for a converted archive. Converted archives retain their source SHA-256.
The current reader accepts earlier files without metadata and checks that
any supplied payload type agrees with the schema. Older applications with
strict readers may reject a new file containing metadata.
