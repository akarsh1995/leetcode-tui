# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [Unreleased]

## [0.6.2](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-tui-db-v0.6.1...leetcode-tui-db-v0.6.2) - 2026-12-18

### Other

- updated the following local packages: leetcode-core, leetcode-tui-shared

## [0.6.2](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-tui-auth-v0.6.1...leetcode-tui-auth-v0.6.2) - 2026-12-18

### Other

- updated the following local packages: leetcode-core, leetcode-tui-config

## [0.6.2](https://github.com/akarsh1995/leetcode-tui/compare/v0.6.1...v0.6.2) - 2026-12-18

### Added

- add solved question filter ([#34](https://github.com/akarsh1995/leetcode-tui/pull/34))
- *(auth)* sign in through an embedded login window

### Fixed

- *(main)* fix closing brace syntax and update Cargo.lock
- *(auth)* remove rookie-cookies to resolve sqlite conflict and fix ci onig build
- *(auth)* retry invalid webview session and isolate login process
- *(auth)* stop the login window from closing before you can use it

### Other

- display instruction to run leetui after successful login ([#31](https://github.com/akarsh1995/leetcode-tui/pull/31))

## [0.6.2](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-tui-core-v0.6.1...leetcode-tui-core-v0.6.2) - 2026-12-18

### Added

- add solved question filter ([#34](https://github.com/akarsh1995/leetcode-tui/pull/34))
- *(auth)* sign in through an embedded login window

## [0.6.2](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-tui-config-v0.6.1...leetcode-tui-config-v0.6.2) - 2026-12-18

### Added

- *(auth)* sign in through an embedded login window

## [0.6.2](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-core-v0.6.1...leetcode-core-v0.6.2) - 2026-12-18

### Added

- *(auth)* sign in through an embedded login window

## [0.6.1](https://github.com/akarsh1995/leetcode-tui/compare/v0.6.0...v0.6.1) - 2026-10-21

### Other

- update Cargo.toml dependencies

## [0.6.1](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-tui-core-v0.6.0...leetcode-tui-core-v0.6.1) - 2026-10-21

### Fixed

- *(deps)* bump dependencies to resolve security advisories

## [0.6.1](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-tui-db-v0.6.0...leetcode-tui-db-v0.6.1) - 2026-10-21

### Added

- *(db)* migrate embedded database from native_db to libsql

## [0.6.1](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-tui-config-v0.6.0...leetcode-tui-config-v0.6.1) - 2026-10-21

### Added

- *(db)* migrate embedded database from native_db to libsql

### Fixed

- *(deps)* bump dependencies to resolve security advisories

## [0.6.1](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-tui-shared-v0.6.0...leetcode-tui-shared-v0.6.1) - 2026-10-21

### Other

- update Cargo.toml dependencies

## [0.6.1](https://github.com/akarsh1995/leetcode-tui/compare/leetcode-core-v0.6.0...leetcode-core-v0.6.1) - 2026-10-21

### Fixed

- *(deps)* bump dependencies to resolve security advisories

- Scroll bar visible list

- Take input directly from the user lc session

- Select multiple tags.

- Summary of the question
    - View more question details

- Invalidate questions cache through `userSessionProgress`


## [0.6.0] - 2026-10-21

### Added
- Question sorting: cycle through ID, Difficulty, Likes/Dislikes ratio, and Acceptance rate using the backtick (`` ` ``) key
- Difficulty filter cycling using the `Tab` key
- Status bar display showing active sorting mode and difficulty level
- Nix flake and package support (`flake.nix`, `default.nix`, `shell.nix`)

### Changed
- Database model `DbQuestion` bumped to version 2 with `likes`, `dislikes`, `acceptance_rate`, and strongly-typed `Difficulty` enum
- Refactored question filtering and sorting into modular components
- Refactored solution submission and test-run logic into separate functions

### Fixed
- Database sync hang at ~10% resolved via REST API bulk sync fallback and HTTP timeouts


## [0.5.2] - 2025-02-01

### Added
- Ability to view markdown styled content when viewing question
- Ability to provide provide problem statement in the solution file
- Adhoc daily question now gets highlighted 
- Progress bar for explicit db sync from the ui by pressing '*'

## [0.5.0] - 2025-01-24

### Fixed

- minor bug fixes


## [0.4.0] - 2024-04-20

### Added

- Lock symbol in front of the question when it is marked premium
- New Key Bindings
- New Layout
- Show help for Keybindings using ? key
- Following symbols for status of the question:
    - Locked problems: 🔐
    - Already Solved: 👑
    - Attempted: 🏃

### Fixed

- Error Serialization dserialization failed key=`memory missing` for lc_1143
- Fix re-request when there's network error in fetching question.

### Removed

- Question jump feature (123G)

## [0.3.0] - 2023-08-10

### Added

- Neetcode 75 question list.
- Search feature on keypress `/`

### Changed

- Not null constraints on the fields that are never null from the server.
- `QuestionModelContainer { question: RefCell<QuestionModel> }` changed to `Rc<RefCell<QuestionModel>>`
    - As prior implemented hash. Hashables should not be mutable.
- Colorscheme as per tokyonight style.

### Fixed

- Some questions did not appear in "All" question list because they were not attached to any topic.
    - To resolve Unknown topic tag is added to the questions which do not have any topic tag.
- App now successfully restores the terminal state. No residual prints on closing the app.
- High CPU usage due to 100ms tick interval. Now tick interval changed to 5 seconds.

## [0.2.0] - 2023-07-30

### Added

- Read question view is scrollable using up and down keys.
- Question line is colored by easy => green, medium => yellow, hard => red.
- Show helps at the bottom/top.
- Open file in the editor to solve by pressing the key e.
- Create solution file in the preferred language
- Run/test the solution against test cases
    - show test case submission stats in the popup
- Submit solution file
- Update table question if solution accepted
- Loading spinner at the top.
- Fix config directories setup for windows
- Submission stats upon successful submit
- Added gif demo using [vhs tape](https://github.com/charmbracelet/vhs)
- Vim like keybinding to jump to a problem (number followed by G (123G) in topic tag "all" questions)

### Fixed

- Failing build windows

## [0.1.0] - 2023-07-19

### Added

- List all tags
    - Array
    - Hash Table
    - Linked List
    - Math
    - Recursion
    - Etc
- List questions related to the tag.

- Stats of the selected tag.
    - Total Attempted, Solved (Easy, Medium, Hard) by tag.

- Scrollable View of questions corresponding to the tags.

- Read question in the popup using `Enter` key on the selected question.
