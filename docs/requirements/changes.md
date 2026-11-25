# `changes`: Detect changes to collected data

It must be possible to detect content changes of collected data,
because it is important to know which requirements, reviews, tests, or traces
might be affected by those changes.

This is especially important in safety-critical domains.

## `changes.track`: Track changes to collected data

*mantra* must be able to automatically track changes to collected data.

*mantra* should **not** rely on an underlying version control system (VCS),
but may add VCS related information if it is available.

### `changes.track.origin`: Track origins of information collected

- **Parents:** ["product", "requirement", "review", "verification", "annotation"]

It must be possible state the origin of gathered information that was converted to a format that *mantra* understands.
For example, requirements are commonly managed with third-party tools and must be extracted and converted to a format
that is understandable by *mantra*. To map the converted data back to its origin, it must be possible to store this information
in the format that *mantra* understands.

#### `changes.track.origin.vcs`: Link changes to VCS

It must be possible to link changes in *mantra* to a particular VCS identifier (e.g. git commit),
because the hash of a content cannot show the change history and only detect that a content has changed.

Products may be developed using different VCS or none at all, so *mantra* must not depend on a particular VCS.

### `changes.track.metadata`: Allow to add metadata for collected information

- **Parents:** ["product", "requirement", "review", "verification", "annotation"]

It should be possible to add metadata to information that is being collected by *mantra*.
Similar to `changes.track.origin`, additional information about possible conversions of the information may be provided,
which is outside the scope of *mantra*.

### `changes.track.requirement`: Track requirement changes

- **Parents:** ["requirement"]

*mantra* must be able to automatically track changes to requirement related collected information.

#### `changes.track.requirement.rename-hint`: Hint for changed requirement IDs

- **Parents:** ["requirement.id"]

The requirement ID cannot be part of tracked changes,
because it is used to uniquely identify requirements.
However, *mantra* should try to detect changes to a requirement ID,
by searching for a requirement with identical previously collected information.
In case such a requirement exists in the collected data,
this information should be used to notify users of a potential renaming of a requirement ID.

**Note:** Users of *mantra* need to know that changing a requirement ID
can only be tracked if no other information of the requirement changes.

### `changes.track.annotation`: Track annotation changes

- **Parents:** ["annotation"]

*mantra* must be able to automatically track changes to annotation related collected information.

#### `changes.track.annotation.changed-hint`: Hint for changed annotations

Annotations may have different identifiers and might require too granular information for unique identification
that could result in frequent added/deleted entries.
Notifying on added/deleted annotation entries should therefore be tried to resolve internally first,
by checking if an annotation may have been moved instead and then note this as change.
e.g. change of source span due to lines inserted above the annotation

### `changes.track.verification`: Track verification changes

- **Parents:** ["verification"]

*mantra* must be able to automatically track changes to verification related collected information.
However, if verification data changes without the timestamp of the verification changing,
a revision entry explaining the change should be added.

### `changes.track.review`: Track changes to reviews

- **Parents:** ["review"]

*mantra* must be able to automatically track changes to review related collected information.
However, if review data changes without the timestamp of the review changing,
a revision entry explaining the change should be added.

## `changes.show`: Visualize detected changes

*mantra* must be able to visualize detected changes
to provide feedback to users.

## `changes.compact_content`: Store content in a way to reduce data duplication

*mantra* should store content in a way that allows to reduce data duplication.
