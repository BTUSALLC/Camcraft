## #4017 - Refuse symbolic links in skill install paths

Check each path entry with `symlink_metadata` before creating directories or
writing the skill. Check from the root or current folder toward the file so
the command can name the first link. `--force` still replaces a regular file.

Checking the file alone would miss links in its parent directories. Resolving
the path first would hide the links. Refuse `..` if a missing directory makes
it impossible to inspect. Creating that directory could expose an unchecked
part of the path.

These checks cover links present during inspection. Preventing another
process from replacing a checked directory would need platform-specific
operations that keep the directory open while writing.
