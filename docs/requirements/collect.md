## `collect`: Collect data

*mantra* related data may be defined in various requirements management tools or text files.
It must be possible to collect relevant data from those tools and files to resolve the state of requirements.

#### `collect.filter`: Use ignore files to restrict the search for data

Many repositories contain files and folders that should be ignored by *mantra*.
e.g. build outputs, git folder, ...

**Implementation Details:**

Most projects already use `.gitignore` files to exclude those files and folders.
Therefore, mantra must adhere to settings of a `.gitignore` file that is found in the current or parent directories of a repository.
Additionally, mantra must offer `.ignore` files to specify files and folders that must be ignored in addition to the `.gitignore` file.

Besides `.ignore`, it must also be possible to use dedicated ignore files per artifact kind to ignore fiels and folders only for those kinds.
e.g. `.mantraignore-requirements`, `.mantraignore-reviews`

**Note:** The `.git` folder must always be ignored, because it cannot hold valid *mantra* related data.
