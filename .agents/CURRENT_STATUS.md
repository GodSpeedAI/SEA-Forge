# Current status

**Status revision:** 444

**Stage:** #167: wizard runs only useradd/install sudo commands

**Summary:** run-demo.sh refuses any command from contract init other than sudo useradd / sudo install

**Verified:**

- bash -n + shellcheck run-demo.sh: clean

**Limits:**

- wizard end-to-end run is the owner's (needs sudo)

**Next:** owner runs run-demo.sh from the integration worktree
