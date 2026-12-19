# <img src="docs/images/icon32.png" width="32" height="32" alt="MindSysTick icon"> MindSysTick

<img src="docs/images/Screenshot1.png" alt="Period menu" align="right" hspace="12" vspace="6" />
Makes a beep every X minutes to remind you that X minutes have passed. 
<br>
<br>
Useful if you often lose track of time while working on a problem. 

<h3>It's lightweight!</h3>

Uses only about 1.2 MB of ram.
Suspends itself when inactive.

<br clear="all">

## Features

<img src="docs/images/Screenshot2.png" alt="Volume menu" align="left" hspace="12" vspace="6" />
<h3>Volume levels!</h3>

<br clear="all">

<img src="docs/images/Screenshot3.png" alt="Suspend alarm menu" align="right" hspace="12" vspace="6" />
<h3>Option to suspend the beeps e.g. when watching a movie!</h3>

<br clear="all">

<img src="docs/images/Screenshot4.png" alt="Tunes menu" align="left" hspace="12" vspace="6" />
<h3>Multiple tunes!</h3>
(open for contribution)

<br clear="all">

## Installation 
1. Download the repository 
2. Compile with `cargo build --release` 
3. Schedule the executable to run at the start of the operating system. For example, by putting it into the `C:\Users\<username>\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup` folder on Windows.


## Settings

Settings are stored as JSON in the user's configuration directory, under `MindSysTick/settings.json`. 
On Windows, this is `C:\Users\<username>\AppData\Roaming\MindSysTick\settings.json`.
