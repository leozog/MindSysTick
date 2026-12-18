# <img src="docs/images/icon32.png" width="32" height="32" alt="MindSysTick icon"> MindSysTick
<table>
  <tr>
    <td width="40%" valign="top">
        Makes a beep every X minutes to remind you that X minutes have passed. 
        <br>
        <br>
        Useful if you often lose track of time while working on a problem. 

### It's lightweight!
Uses only about 1.2 MB of ram.
Suspends itself when inactive.
    </td>
    <td width="60%" valign="top">
        <img src="docs/images/Screenshot1.png" alt="Screenshot1">
    </td>
  </tr>
</table>

## Features
<table>
<tr>
  <td width="60%" valign="top">
    <img src="docs/images/Screenshot2.png" alt="Screenshot2">
  </td>
  <td width="40%" valign="top">

### Volume levels!
    
  </td>
</tr>
</table>

<table>
<tr>
  <td width="40%" valign="top">

### Option to suspend the beeps e.g. when watching a movie!

  </td>
  <td width="60%" valign="top">
    <img src="docs/images/Screenshot3.png" alt="Screenshot3">
  </td>
</tr>
</table>
<table>
<tr>
  <td width="60%" valign="top">
    <img src="docs/images/Screenshot4.png" alt="Screenshot4">
  </td>
  <td width="40%" valign="top">

### Multiple tunes!
(open for contribution)

  </td>
</tr>
</table>

## Installation 
1. Download the repository 
2. Compile with `cargo build --release` 
3. Schedule the executable to run at the start of the operating system. For example, by putting it into the `C:\Users\<username>\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup` folder on Windows.


## Settings

Settings are stored as JSON in the user's configuration directory, under `MindSysTick/settings.json`. 
On Windows, this is `C:\Users\<username>\AppData\Roaming\MindSysTick\settings.json`.
