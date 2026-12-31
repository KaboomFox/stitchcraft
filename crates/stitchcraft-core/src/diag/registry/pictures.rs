//! The diagnostic codes of the pictures `stitch` reads itself, `SC-x12xx`: a photo's subject cut out, and a photo's
//! colours picked. They are a part of the registry ([`super`]) in a file of its own, as automatic digitizing's
//! are, which keeps the table's file under the size limit. An entry is added here, in the order of its code, and
//! nowhere else.

/// Gives `$before`, the entries before the pictures', and these, the last, to the macro `$registry`.
macro_rules! picture_codes {
    ($registry:ident, { $($before:tt)* }) => {
        $registry! {
        $($before)*

        /// Retired in M13.119, which builds the subject cut-out's 3 models into `stitch`: StitchCraft no longer
        /// gives this code. Before that, `stitch` fetched them on first use into the folder `STITCHCRAFT_MODELS`
        /// named, or else `stitchcraft/models` in your cache folder, and this said that one couldn't be fetched or
        /// wasn't the file expected. Neither is read any more, and you can delete the folder.
        CutoutModelsNotReady = "SC-E1201", Error, "Subject cut-out's models not ready (retired)";

        /// `--subject` cuts a picture's subject out of a box: the one `--subject-box` gives, or else the one
        /// U²-Net-p finds round the main subject. U²-Net-p found none, as no part of its map reaches a half, or
        /// MobileSAM kept no pixel. Nothing was written but the report.
        ///
        /// Give the subject's box with `--subject-box X0,Y0,X1,Y1`, in the picture's pixels, and mark a point of
        /// the subject with `--subject-point X,Y` if nothing is kept still.
        CutoutNoSubject = "SC-E1202", Error, "No subject found to cut out";

        /// `--subject` and `stitch cutout` decode the picture themselves. It isn't a PNG or JPEG file the cut-out
        /// reads, or it is more than 16,384 px on a side or 50 megapixels in all. Nothing was written but the
        /// report.
        ///
        /// The message says why. Give a PNG or JPEG file within those sizes, or plan the picture without
        /// `--subject`.
        CutoutPictureUnreadable = "SC-E1203", Error, "Picture could not be read for the cut-out";

        /// The cut-out's models are built into `stitch`, and tract, which runs them, refused one on this computer.
        /// Nothing was written but the report.
        ///
        /// The message ends with what tract said. Please report it at StitchCraft's issues with the message.
        /// Without `--subject`, the picture plans as before.
        CutoutModelUnrunnable = "SC-E1204", Error, "Cut-out model could not be run";

        /// tract seeds a model's random operator from the computer's own randomness when the model gives no
        /// seed, so a model with one would cut a picture out otherwise on each run. StitchCraft's models have none,
        /// and `stitch` refuses any model that has one, before it runs. Nothing was written but the report.
        ///
        /// The message names the model and the operator. Please report it.
        CutoutModelRandom = "SC-E1205", Error, "Cut-out model has a random operator";

        /// `--subject` cut the picture's subject out before VectorCraft traced it, or `stitch cutout` cut it out:
        /// MobileSAM kept the pixels of an alpha of 128 or more, which Image Trace keeps, and the picture was
        /// cropped to them, everything else transparent.
        ///
        /// The message gives the box the subject was cut out of, which `--subject-box` gave or U²-Net-p found,
        /// how much of the picture is kept, and the cut-out's size. To correct it, give another box, or mark
        /// points with `--subject-point` and `--not-subject`. `--cutout FILE` writes the cut-out to look at.
        CutoutMade = "SC-I1206", Info, "Subject cut out";

        /// A build of `stitch` may leave the subject cut-out out, and its models and tract with it: its `cutout`
        /// feature, on by default. This `stitch` was built without it, as the WASI build that makes StitchCraft's
        /// golden files is, so `--subject` and `stitch cutout` can't run. Nothing was written but the report.
        ///
        /// Plan the picture without `--subject`, or use a `stitch` built with its default features.
        CutoutLeftOut = "SC-E1207", Error, "Subject cut-out left out of this build";

        /// The picture is a photo, not a flat drawing, so `stitch` picked a few colours from it, 8 unless
        /// `--colours` says otherwise, laid the photo flat in them, and had VectorCraft trace that. The threads
        /// of the plan are those colours, not the machine's few: choose the spool nearest each. The machine's
        /// screen names each by the nearest colour of its own list, which the list of threads gives beside it.
        ///
        /// The message gives each colour, the one that covers most first. Ask for another count with
        /// `--colours`, though each colour more is a thread change more, or name threads of the machine with
        /// `--keep-colour` and `--drop-colour`: the colours are then picked from the machine's threads.
        ///
        /// With `--style photo` every picture is laid so. The message then says when its pixels are those of a flat
        /// drawing. A logo keeps its own colours and its small lettering without the style.
        ///
        /// Without a style, a picture with the flat pixels of a drawing is laid so too when the rest of it falls into more
        /// than 9,000 pieces, as a tree before a white sky does. No logo measured has more than 4,640. The message then says so.
        /// So is one with many rough places, as fur and leaves are, where no pixel is flat and the light changes to and fro.
        /// If the picture is a drawing all the same, give `--style logo`: it is traced in its own colours, which can take
        /// minutes, or end with an error when it is too much to plan.
        PhotoLaid = "SC-I1208", Info, "Photo laid in a few colours of its own";

        /// `stitch` couldn't read the picture's pixels, so it couldn't tell whether it is a photo and pick
        /// colours from it. VectorCraft traced the picture as it is, in the machine's threads, which are few and
        /// vivid: a photo's skin, fur or grass sews in colours it doesn't have. The message says why: the file is
        /// more than 16,384 px on a side or 50 megapixels in all, or this `stitch` was built without its `cutout`
        /// feature, which decodes pictures and is on by default.
        ///
        /// Nothing to do for a flat drawing. For a photo, give a smaller picture.
        PhotoNotRead = "SC-W1209", Warning, "Picture's colours not read";

        /// Planned as it was first laid flat, the photo took more than 9 thread changes. Each is a rethread by hand
        /// on a machine with one needle. So `stitch plan` laid the photo again with fewer small patches, had
        /// VectorCraft trace it and planned it again, and while that wasn't enough in 7, 6 and then 5 colours.
        /// The plan is the one with the fewest thread changes.
        ///
        /// The message gives the thread changes at first and now, which may still be more than 9. A photo is laid
        /// again only when `--colours` isn't given: give `--colours 8` to keep the first, or a smaller count for
        /// fewer changes.
        PhotoLaidAgain = "SC-I1210", Info, "Photo laid again for fewer thread changes";

        /// A photo is laid flat at 8 pixels to the millimetre before VectorCraft traces it. This one sews larger than
        /// 250 cm², more than 130 by 180 mm, and at that many pixels laying it would take more work than the budget
        /// allows. So it was laid at fewer, and the edges of its patches follow the photo less closely. Patches so small
        /// that only the finer picture would show them join what is round them.
        ///
        /// The message gives how many pixels to the millimetre it was laid at. Nothing to do: on a photo that large the
        /// eyes of a face are far larger than a pixel.
        PhotoLaidCoarser = "SC-I1211", Info, "Photo laid coarser for its size";

        /// Planned as it was first laid flat, the photo took more than 9 thread changes. Each is a rethread by hand
        /// on a machine with one needle. A thread is often threaded a second time for a few small areas alone, a
        /// highlight on a cheek or a mark on a wall. So the cheapest of those took the thread of an area they overlap,
        /// and the photo keeps all its colours. An area costs more the larger it is, the further from the photo the
        /// other thread is, and the more the photo stands out there.
        ///
        /// The message gives the thread changes at first and now, how many areas changed and how much they cover.
        /// `--traced` writes the document with their new threads. Where no such areas bring the photo to 9, it is laid
        /// again more simply (SC-I1210), and so it is where they would change what the photo shows. Give `--colours 8`
        /// to keep every area's own thread.
        PhotoThreadsShared = "SC-I1212", Info, "Small areas in a neighbour's thread for fewer thread changes";

        /// The picture is a flat drawing, such as a logo, and VectorCraft traced it in the colours it is drawn in, not in
        /// the machine's threads, which are few and vivid. The blends along its soft edges and the noise of a JPEG file
        /// are no colours of it.
        ///
        /// The message lists the colours, and beside each the machine's thread nearest it, which its screen may show, and
        /// how far off that is (CIEDE2000: under 3 is hard to see). Choose the spool nearest the colour. `--colours`
        /// asks for fewer. The colour of a thin line that lies between those of what is round it can be missed: name one
        /// of its pixels with `--keep-colour X,Y`.
        ///
        /// Its thin parts, such as small letters, sew as they are drawn. In other traced art they merge into what lies round them.
        /// `--set auto_fill_uneven=true` merges a drawing's too.
        DrawingColours = "SC-I1213", Info, "Drawing traced in its own colours";

        /// A photo sews in a few threads, and they are shared out over the whole of it. A lawn or a shelf can take threads
        /// that a dark face needs. So with `--style photo`, or without a style, `stitch` laid the photo twice: once with every part counted
        /// alike, and once with its subject, found as `--subject` finds it, counted 4 times as much as the background and
        /// its small clear spots, as eyes are, held on to. The second picture sews only when no part of the photo gets a
        /// colour far worse than in the first, and the subject's spots show better. Here it does.
        ///
        /// The background may sew in fewer colours than before, and there can be a few more threads to cut. A light animal on
        /// a ground of nearly its own colour can lose its outline. Look at the preview, and name the threads yourself with
        /// `--keep-colour` if something is missing: the photo is then laid once.
        PhotoSubjectFavoured = "SC-I1214", Info, "Photo's subject given a larger share of the threads";

        /// With `--style photo`, or without a style, `stitch` lays a photo a second time, with its subject counted more than the background, and
        /// sews the better of the 2 pictures (`SC-I1214`). No subject was found in this photo, or the search for it
        /// failed, so it was laid once with every part counted alike. The message ends with the reason.
        ///
        /// Nothing to do for a photo of a place, which has no subject. If yours has one, crop the photo closer to it.
        PhotoSubjectUnknown = "SC-I1215", Info, "Photo has no subject to favour";

        /// The picture was given without a style and `stitch` took it for a photo, so it is laid and planned as with
        /// `--style photo`: every shape is filled, its largest area is sewn too, and it is planned again where it sews thick.
        ///
        /// If it is a logo, give `--style logo`. If it is a photo of a sewn patch, `--style patch` sews it in the patch's own few threads.
        PhotoStyled = "SC-I1216", Info, "Picture taken for a photo";

        /// The picture was given without a style and `stitch` took it for a photo of a thing on plain white paper: nearly the
        /// whole edge of the picture is one flat, light colour. So it is laid and planned as with `--style photo`, but
        /// the paper isn't sewn, nor its soft shadows. All the colours are picked from the thing.
        ///
        /// Paper that the thing encloses sews. A white thing can lose parts to the paper: look at the preview.
        ///
        /// To sew the paper too, give `--style photo`. If it is a logo, give `--style logo`.
        PhotoOnPaper = "SC-I1217", Info, "Photo's plain white ground left out";

        /// With `--style patch` a picture is read as a patch that was sewn: light, shade and the shine of satin are told from its
        /// threads, and it is laid flat in those. The message lists them, the one that covers most first. A photo of a patch
        /// has many more colours than the patch has threads.
        ///
        /// 2 threads of nearly one hue can be read as one, and so can a colour that only a few tiny details have. Name a pixel of
        /// what is missing with `--keep-colour X,Y`. Ask for fewer threads with `--colours`.
        PatchLaid = "SC-I1218", Info, "Patch laid in its threads";

        /// With `--style patch` what lies round the patch isn't sewn: a light, nearly grey backdrop that reaches the picture's edge, and
        /// the patch's soft shadow on it. The patch then fills the size asked for.
        ///
        /// A white border on a white backdrop can go with it: look at the preview. Crop the picture to the patch, or
        /// give `--style logo`.
        PatchCutOut = "SC-I1219", Info, "What lies round a patch left out";

        /// Each pixel of the picture lies a little off its colour, by chance. Programs that make pictures leave such grain, and so do
        /// scans. `stitch` took it off, found a flat drawing under it, such as a logo, and traced that in the colours it is drawn in
        /// (`SC-I1213`). With the grain left on, the drawing would have been taken for a photo and sewn in blends of its grain.
        ///
        /// Details fainter than about 3 times the grain go with it: compare the preview with the picture. If it is a photo, give
        /// `--style photo`.
        DrawingGrain = "SC-I1220", Info, "Drawing traced without grain";
        }
    };
}
