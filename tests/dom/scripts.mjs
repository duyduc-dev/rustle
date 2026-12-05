// What is done to each page, one step after another.

export const scripts = {
  page: [
    ["call", "main"], ["click", "row 0"], ["click", "row 2"], ["click", "row 2"], ["click", "row 1"],
    ["click", "more"], ["click", "more"], ["click", "extra 1"], ["click", "extra 2"], ["click", "twice"],
    ["click", "remove"], ["call", "read", "host"], ["call", "write", "host", "n", 50], ["call", "read", "host"],
    ["call", "read", "app"], ["call", "read", "nowhere"], ["call", "write", "app", "all", 2], ["call", "main"],
    ["click", "row 1"],
    // The second run of `main` made the elements that are used from here.
    ["type", "section:last-of-type #typed", "hello"], ["press", "section:last-of-type #typed", "a"],
    ["press", "section:last-of-type #typed", "Enter"], ["tap", "section:last-of-type #check"],
    ["tap", "section:last-of-type #check"],
    ["call", "field", "r"], ["type", "#r", "one"], ["call", "drop", "r"],
    ["call", "field", "w"], ["type", "#w", "two"], ["call", "wipe", "w"],
    ["call", "field", "m"], ["type", "#m", "three"], ["call", "move", "m"], ["type", "#m", "again"],
    ["call", "drop", "m"], ["call", "read", "host"],
    ["press", "article:last-of-type #printed", "z"], ["press", "article:last-of-type #printed", "Enter"],
    ["tap", "aside:last-of-type button"], ["tap", "aside:last-of-type button"], ["tap", "aside:last-of-type button"],
    // Each of these waits until the timers it started have run. The late timer
    // (1000 ms) is far after the three quick ones (5 ms each), so that a busy
    // machine cannot change which runs first.
    ["settle", "footer:last-of-type .start", 1300], ["settle", "footer:last-of-type .cancel", 1300],
    ["type", "footer:last-of-type input", "first"], ["tap", "footer:last-of-type .send"],
    ["type", "footer:last-of-type input", "second"], ["press", "footer:last-of-type input", "Enter"],
    ["press", "footer:last-of-type input", "q"],
    ["tap", "nav:last-of-type .remember"], ["tap", "nav:last-of-type .remember"],
    ["press", "figure:last-of-type #first", "k"], ["chord", "figure:last-of-type #first", "m", 8],
    ["chord", "figure:last-of-type #first", "n", 3], ["chord", "figure:last-of-type #first", "o", 4],
    ["mouse", "figure:last-of-type p", "dblclick"], ["mouse", "figure:last-of-type", "mouseenter"],
    ["mouse", "figure:last-of-type", "mouseleave"], ["click", "focus them"], ["click", "change them"],
  ],
  todo: [
    ["call", "main"], ["click", "Add"], ["type", "#app > input", "milk"], ["click", "Add"],
    ["type", "#app > input", "bread"], ["press", "#app > input", "Enter"],
    ["press", "#app > input", "Enter"], ["press", "#app > input", "x"],
    ["tap", "#app li:nth-of-type(1) input"], ["tap", "#app li:nth-of-type(2) input"],
    ["tap", "#app li:nth-of-type(1) input"], ["press", "#app > input", "Enter"],
    ["tap", "#app li:nth-of-type(2) button"], ["tap", "#app li:nth-of-type(1) button"],
    ["tap", "#app li:nth-of-type(1) button"], ["type", "#app > input", "eggs"], ["click", "Add"],
  ],
  counter: [
    ["call", "main"], ["click", "+"], ["click", "+"], ["click", "-"], ["click", "reset"], ["click", "+"],
  ],
};
