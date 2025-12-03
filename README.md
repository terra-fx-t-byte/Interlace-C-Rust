<p align="center"><strong>Interlace-C-Rust</strong></p>



****

<p align="center">Create projects with C and Rust with this simple template</p>

****

<p align="center"><strong>What is this project about?</strong></p>

<p align="center">This project's purpose is to become a template for everyone wishing to develop software with languages, as C and Rust.</p>

****
<p align="center"><strong>How does it work?</strong></p>

<p align="center">Building consists of 3 stages:</p>
<h4>
 <ol>
  <li>Compiling lib.rs (Rust code) into a static library.</li>
  <li>Compiling the C code and then linking it with rust static library.</li>
  <li>Cleaning up the cargo folder, compiled and linked file is in /build directory, depending on platform you build for.</li>
</ol> 
</h4>

****

<p align="center"><strong>How do i start?</strong></p>
To successfully start working you need to:
<h4>
  <br>
 <ul>
  <li>Clone the repository, and make sure you have installed dependencies, such as <code>mingw-64</code> and <code>rustup</code> with <code>x86_64-pc-windows-gnu target</code> to build windows <code>.exe</code> file on linux, and <code>clang</code> with <code>rustup</code> to compile the code </li>
  <li>Use one of the scripts to build the project, if scripts aren't working make sure they have a right to be executed.</li>
  <li>Done!</li>
</ul> 
</h4>
