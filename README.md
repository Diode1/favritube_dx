# FavriTube_dx

Want to have quick searchable access to all your *YouTube favorites* without distraction from the clickbait that now infests the real site? With FavriTube_dx you can do just that.

FavriTube_dx allows you to assemble a database of all your favorite YouTube clips, and to quickly find and play any of them. To avoid copyright issues, it does *not* download files, but instead just saves their URLs along with their titles and displays them with thumbnails
in a gallery. Clicking on any gallery item plays it in embedded mode.

# Searching

FavriTube_dx filters video items on a keyword from its title and/or a category like Sport, Comedy, Music-classical, etc. It does not use the original YouTube category scheme which
is somewhat limited in practice in not necessarily matching your categorization ideas.

*Title searches are incremental*, i.e. the video gallery updates immediately as you type in a search term.

# User Interface

FavriTube_dx is a Dioxus web-based program that *runs in any web browser*.  Although it was developed on a Linux system it uses no Linux-specific items so should also compile an run under other operating systems supported by Dioxus. 

# Speed

FavriTube_dx is written in Dioxus (a Rust framework) so **its user interface is very fast**.  Much faster than a prior version that was written in NextJS (a javaScript framework).

# Streaming

FavriTube_dx relies on streaming data from YouTube so it requires an active Internet connection.
Assuming that you have a good Internet connection, it is important that any such streaming 
application does not introduce unnecessary delays into the streaming process. *The Rust language used to develop FavriTube_dx really excels in this regard as Rust does not use a garbage-collection system that is a 'feature' of almost any other computer language including JavaScript.* The garbage collection process interrupts program flow at indeterminate intervals to cleanup no longer needed items from memory. These glitches have
the potential to introduce dropouts that could cause click in an audio stream, and possible temporary video fallback to a lower resolution setting. In simple terms Rust forces the program developer to design-out these potential glitches before they are ever compiled into the program.

# Installation

1. Clone the FavriTube_dx source from the relevan Github repository.
2. Move into "src" directory, open a terminal, and enter the command: dx serve --platform web. This will result in the necessary dependancies being downloaded and the program to compile. Give it up to 10 minutes on the first run. Subsequent runs will take only a few seconds to compile.
3. Open your web browser and navigate to http://localhost:8080. Wait for the browser code to compile and the home page to appear.
4. As soon as the app does any operation that needs database access one will be automatically created in the root directory.

# Evaluation

1. Click the "Get Started" button on the Home page which will take you to the Import page.
2. Click the "Add Public Domain Examples" button. This will create a Public-domain category and insert 12 Public Domain video references into the database for your evaluation of the app.
3. Move to the Gallery page and confirm that these videos are present. 
4. Click any video thumbnail to play it.
 
# Imports

1. Open the Imports page. Also open a second browser tab and navigate it to youtube.com.
2. Find any video that you like and copy it's URL from the browser navigation bar.
3. Move back to the FavriTube_dx tab and paste this URL into the import area before hitting the "Submit" button. Clicking Submit will create the new database entry as evidenced by an "Imported" confirmation in the right-hand text area of the Import page. You should also be able to find and play the new video in the Gallery.
4. You can paste as many URLs into the import area that you wish before clicking Submit to create them as a batch.
5. *Videos will not be duplicated*. If you try to paste the same URL into the import area more than once it will appear as an "Exists" confirmation entry  and that insert will be skipped.
6. A few YouTube videos will be flagged to be played only on YouTube. You will need to click "Play on YouTube" in the gallery entries for these.
7. You do not need to be logged into YouTube to import unless you need age-restricted items.

# No longer need the Public Domain app valuation videos?

Simply click the "Remove Public Domain Videos" button on the imports page to delete them.

# Backup/Restore

Once you have a few hundred videos in you collection it would be a shame to lose your effort expended in gathering them. The "New Backup" button on the "Maint" page backs up your entire database at any time. Only the most recent 5 backup files are kept with older ones being automatically discarded.

Another backup option is the "Save URLs to File" button on the Maint page. This simply saves all the URLs which can be pasted back into the Import page at any time to reconstruct the data.

# Categories

Choose any video in the Gallery and click on its Menu button to open the Categorizer. Here you can assign any category to the currently selected video, You will first need to create at least the appropriat category with a name other than "Any". E.g Sport-football, Sport-Cricket, Comedy, etc. If you no longer need a category you may delete it, but only if its entry has a Del button signifying that it is not already in use.

# Searching

When you open the Gallery page 3 extra controls appear in the main navigation bar.
    1. A Category dropdown that allows you to filter by category. The Any option shows everything.
    2. A search input control. This does incremental searches on title shuch that entering "b' will find any titles containing "b" or "B". Enter Bach, or bach etc. to find titles containing "Bach", i.e. it is case insensitive as well as position insensitive.
    4. A Pagination control. FavriTube_dx loads only 8 videos per galley page to optimize loading speed. Move though all entries using the arrow buttons. 

# Deleting Videos

You can delete videos by first marking them via the Mark checkbox above each. Then go to the Maint page and click "Delete Marked Videos" to delete them as a batch. You can also delete unwanted entries from the Report page.

# Report

A Report button is provided in several places in the application. This displays a paginated list. You can also delete items using the report if you wish. 

---

# Running the Server standalone

Once compiled, the server executable can be found in the path *favritube_dx/target/dx/favritube_dx/debug/web/Server along with its database and Public
folder. You can run the Server exe standalone if you wish. Remember to open your web-browser on localhost:8080. 

---


# ScreenShots

## Home Page: ![alt text](screenshots/HomePage.png)

---

## Import Page: ![alt text](screenshots/ImportPage.png)

---

## Gallery Page: ![alt text](screenshots/GalleryPage.png)

---

## Maintenance Page: ![alt text](screenshots/MaintenancePage.png)

---

## About Page: ![alt text](screenshots/AboutPage.png)

---

## Report:![alt text](screenshots/Report.png)


---

# Licence

This project is dual licensed under the MIT and Apache 2.0 licenses. 
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this repository, by you, shall be licensed as MIT or Apache
2.0, without any additional terms or conditions.

---