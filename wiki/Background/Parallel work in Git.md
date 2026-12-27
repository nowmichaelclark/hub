# Parallel work in Git

---

In software development, **parallel work in Git** means that several people or programs change one repository at the same time, each on a branch of their own. Git can combine the text of such branches without help in most cases. It cannot tell whether the combined program still works.

Two kinds of fault are typical. A merge without any conflict can give code that does not compile or that behaves wrongly, because each branch was correct only with the code that it started from. A file can also be missing from a commit with no warning, because an ignore rule matched it. Both faults stay hidden on the computer where the work was done, and they appear on a clean copy or on the server.

*Commands that check without changing the current working folder*

| Question | Command |
|---|---|
| Would two branches merge? | `git merge-tree --write-tree A B` |
| Which rule hides this file? | `git check-ignore -v PATH` |
| What does a clean copy contain? | `git worktree add --detach ../clean BRANCH` |

**Contents**

- 1 Separate working folders
- 2 Conflicts that Git cannot see
- 3 Trial merges
- 4 Files that change on every branch
- 5 Ignored files
- 6 Checks on the server
- 7 See also
- 8 References

## Separate working folders

One repository can have several working folders. The command `git worktree add` makes a new one with its own branch, its own index and its own `HEAD`, the mark of the current commit. Branches and tags are shared by all of them. By default, Git refuses to open a branch that is already open in another folder, which prevents two workers from moving the same branch. The option `--detach` opens the same commit without the branch.[1]

Two workers in one folder have no such protection. One can change a file while the other builds, or commit files that the other has not finished. A folder that is no longer needed is removed with `git worktree remove`, which refuses when files in it are changed or untracked.[1]

## Conflicts that Git cannot see

Martin Fowler described the problem in 2011 under the name semantic conflict: two changes that can be merged safely as text, but that still make the program behave in another way. In his example, one developer renames a method while another adds new calls to the old name on a branch. The merge is clean and the program is broken. In a statically typed language, where the types of values are checked before the program runs, the compiler finds this case. It does not find a change such as moving a side effect out of a method.[2]

Fowler's advice is to have tests that check the assumptions of the code, and to merge often, so that less work is built on assumptions that no longer hold.[2] A new parameter of a function, a new rule in a test and a new meaning of a shared number are common causes.

## Trial merges

`git merge-tree --write-tree` performs a merge without a new commit, and it neither reads nor writes the working folder or the index. Its exit status is 0 for a clean merge and 1 for a merge with conflicts. Any other number means that an error stopped the merge.[3] A branch name that does not exist also gives 1, however, with an error message and no result.[4] A script can therefore test each pair of open branches in a short time while the work goes on.

A clean result covers only the text. To find semantic conflicts, the trial merge has to be built and tested, for example in a separate working folder that is thrown away afterwards. The order matters when several branches wait. The second branch must be tested on top of the first and not only on the old main branch.

When the same conflict has to be solved more than once, `git rerere` can remember the solution. It records the conflict and the manual result, and it applies the result when the same conflict appears again. It works only after `rerere.enabled` is set.[5]

## Files that change on every branch

Some files collect changes from all work: a list of tasks, a change log, a set of stored test results. Branches that both add lines at the same place, such as the end of the list, conflict there. Smaller files with one subject each make this rarer.

Stored test results have a special trap. If two branches each change the output of a generator, each stores its own new numbers. After a merge, neither set is right, because the merged program makes a third output. Choosing one side of the conflict then gives a test that fails, or, if the numbers are stored again without a look at the output, a test that hides a fault. The numbers must be made again from the merged code. [[Checking generated worlds|Background/Checking generated worlds]] describes such stored results.

## Ignored files

A `.gitignore` file lists patterns for files that Git should leave alone. The place of the slash decides how far a pattern reaches. A pattern with a slash at the beginning or in the middle counts from the folder of the `.gitignore` file. A pattern with no slash, or with one only at the end, matches at any level below. The documentation gives the example that `frotz/` matches both a folder `frotz` and a folder `a/frotz`.[6] A line such as `build/`, meant for one output folder, therefore also hides every other folder with the name `build`, wherever it is.

A pattern that starts with an exclamation mark brings files back. It has a limit: a file cannot be brought back if one of its parent folders is excluded, because Git does not look inside excluded folders.[6] The order of the lines matters too, since the last pattern that matches decides. The rules have no effect on files that Git already tracks,[6] so an old file in a folder keeps working while a new file beside it is silently left out.

`git check-ignore -v` prints the rule that matches a path, with its file and line number.[7] A check that runs on a clean copy finds the missing file, while the computer of its author still has it.

## Checks on the server

On GitHub, a workflow for a pull request normally tests the merge of the branch and its target, and not the branch alone. It does not run while the two have a merge conflict.[8] A pull request that shows no checks at all may therefore only have a conflict. The result also becomes old when another change reaches the target branch first.

A merge queue closes this gap. It builds a temporary branch for each waiting pull request, with the newest state of the target and all the changes that are ahead of it, and it merges only if the required checks pass there. GitHub offers it for public repositories that belong to an organization, and for private ones on its Enterprise Cloud plan.[9] In other repositories, a worker can do the same by hand: bring the branch up to date, wait for the checks, and merge before anything else does.

Scheduled workflows run only on the default branch.[8] A nightly test that is changed on a branch thus runs for the first time after the merge, unless it can also be started by hand.

## See also

- [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]
- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Property-based testing|Background/Property-based testing]]

## References

1. ["git-worktree"](https://git-scm.com/docs/git-worktree). *Git documentation*. Retrieved December 26, 2026.
2. Fowler, Martin (August 4, 2011). ["Semantic Conflict"](https://martinfowler.com/bliki/SemanticConflict.html). *martinfowler.com*. Retrieved December 26, 2026.
3. ["git-merge-tree"](https://git-scm.com/docs/git-merge-tree). *Git documentation*. Retrieved December 26, 2026.
4. ["help.c"](https://github.com/git/git/blob/master/help.c). *Git* source. GitHub. Retrieved December 26, 2026.
5. ["git-rerere"](https://git-scm.com/docs/git-rerere). *Git documentation*. Retrieved December 26, 2026.
6. ["gitignore"](https://git-scm.com/docs/gitignore). *Git documentation*. Retrieved December 26, 2026.
7. ["git-check-ignore"](https://git-scm.com/docs/git-check-ignore). *Git documentation*. Retrieved December 26, 2026.
8. ["Events that trigger workflows"](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows). *GitHub Docs*. Retrieved December 26, 2026.
9. ["Managing a merge queue"](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue). *GitHub Docs*. Retrieved December 26, 2026.
