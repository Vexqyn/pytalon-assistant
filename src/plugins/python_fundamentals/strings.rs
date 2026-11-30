//! Topic 10: Strings, ported line for line from `topics_intermediate.py`.

use crate::app::reply::print_global_separator;
use crate::assistant::get_global_examples_valid_input;
use crate::console;

use super::sections::{self, Section};

fn string_basics() {
    print_global_separator();
    console::say("📘 PART 1: String Basics & Creation");
    print_global_separator();

    console::say(
        r#"
    📝 BASIC STRING EXAMPLES:
    name = 'Alice'                    # Single quotes
    greeting = "Hello, World!"        # Double quotes
    paragraph = '''This is a           # Multi-line string
    multi-line string that
    spans several lines.'''

    🎯 KEY POINTS:
    • Strings can use single, double, or triple quotes
    • Triple quotes allow multi-line strings
    • Strings are IMMUTABLE (cannot be modified)
    • Use len() to get string length
    "#,
    );

    let examples_choice = get_global_examples_valid_input("\n🔹 Want to see examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   text = \"Python Programming\"");
        console::say("   Length: 18 characters");
        console::say("   Type: <class 'str'>");
        console::say("   Uppercase: PYTHON PROGRAMMING");
        console::say("   Lowercase: python programming");
    }
}

fn string_indexing() {
    print_global_separator();
    console::say("📘 PART 2: Indexing & Slicing");
    print_global_separator();

    console::say(
        r#"
    🔤 INDEXING (Accessing individual characters):
    Python uses ZERO-BASED indexing

    Positions:   0   1   2   3   4   5
    String:     P   y   t   h   o   n
    Index:      0   1   2   3   4   5
    Negative:  -6  -5  -4  -3  -2  -1

    🔪 SLICING (Getting parts of string):
    Syntax: string[start:end:step]
    • start: Starting index (inclusive)
    • end: Ending index (exclusive)
    • step: Jump size
    "#,
    );

    let examples_choice = get_global_examples_valid_input("\n🔹 Want to see examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   text = \"PythonProgramming\"");
        console::say("   text[0] = 'P'           # First character");
        console::say("   text[-1] = 'g'         # Last character");
        console::say("   text[0:6] = \"Python\"     # Characters 0 to 5");
        console::say("   text[6:] = \"Programming\"       # From index 6 to end");
        console::say("   text[::-1] = \"gnimmargorPnohtyP\"   # Reversed string");
    }
}

fn string_operations() {
    print_global_separator();
    console::say("📘 PART 3: String Operations");
    print_global_separator();

    console::say(
        r#"
    ⚙️ CONCATENATION (+): Joining strings
    str1 = "Hello"
    str2 = "World"
    result = str1 + " " + str2  # "Hello World"

    🔁 REPLICATION (*): Repeating strings
    laugh = "ha" * 3  # "hahaha"
    separator = "-" * 20  # "--------------------"

    🔍 MEMBERSHIP (in/not in): Check substring
    text = "Python is awesome"
    has_python = "Python" in text  # True
    has_java = "Java" not in text  # True
    "#,
    );

    let examples_choice = get_global_examples_valid_input("\n🔹 Want to see examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   str1 = \"Hello\"");
        console::say("   str2 = \"World\"");
        console::say("   Concatenation: str1 + ' ' + str2 = \"Hello World\"");
        console::say("   Replication: 'ha' * 3 = \"hahaha\"");
        console::say("   Membership: 'Python' in 'Python Programming' = True");
    }
}

fn string_methods() {
    print_global_separator();
    console::say("📘 PART 4: String Methods");
    print_global_separator();

    console::say(
        r#"
    🛠️ COMMON STRING METHODS:

    ✂️ TRIMMING:
    spaced = "   Hello   "
    stripped = spaced.strip()      # "Hello"
    left_stripped = spaced.lstrip() # "Hello   "
    right_stripped = spaced.rstrip() # "   Hello"

    🔎 SEARCHING:
    text = "Python Programming"
    find_pro = text.find("Pro")    # 7 (index where found)
    count_n = text.count("n")      # 2 (count of 'n')

    🔀 SPLITTING & JOINING:
    sentence = "Python,Java,C++"
    languages = sentence.split(",") # ["Python", "Java", "C++"]
    new_sentence = "-".join(languages) # "Python-Java-C++"

    🔧 REPLACING:
    text = "I love Java"
    new_text = text.replace("Java", "Python") # "I love Python"
    "#,
    );

    let examples_choice = get_global_examples_valid_input("\n🔹 Want to see examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   text = \"   Python Programming   \"");
        console::say("   strip(): \"Python Programming\"");
        console::say("   upper(): \"   PYTHON PROGRAMMING   \"");
        console::say("   lower(): \"   python programming   \"");
        console::say("   replace('Python', 'Java'): \"   Java Programming   \"");
        console::say("   split(): ['Python', 'Programming']");
    }
}

fn string_formatting() {
    print_global_separator();
    console::say("📘 PART 5: String Formatting");
    print_global_separator();

    console::say(
        r#"
    🎨 STRING FORMATTING METHODS:

    1️⃣ f-strings (Python 3.6+): RECOMMENDED!
    name = "Alice"
    age = 25
    message = f"My name is {name} and I am {age} years old."
    # Result: "My name is Alice and I am 25 years old."

    2️⃣ format() method:
    message = "My name is {} and I am {} years old.".format(name, age)

    3️⃣ % formatting (old style):
    message = "My name is %s and I am %d years old." % (name, age)

    🎯 NUMBER FORMATTING:
    price = 49.9999
    formatted = f"Price: ${price:.2f}"  # "Price: $50.00"

    pi = 3.1415926535
    formatted_pi = f"Pi: {pi:.4f}"     # "Pi: 3.1416"
    "#,
    );

    let examples_choice = get_global_examples_valid_input("\n🔹 Want to see examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   name = \"Alice\", age = 25, price = 49.9999");
        console::say("   f-string: f'Name: {name}, Age: {age}' = \"Name: Alice, Age: 25\"");
        console::say("   format(): 'Name: {}, Age: {}' = \"Name: Alice, Age: 25\"");
        console::say("   Number formatting: f'Price: ${price:.2f}' = \"Price: $50.00\"");
    }
}

fn string_errors() {
    print_global_separator();
    console::say("📘 PART 6: Common Errors & Best Practices");
    print_global_separator();

    console::say(
        r#"
    ⚠️ COMMON STRING ERRORS:

    1️⃣ IMMUTABILITY ERROR:
    text = "Hello"
    text[0] = "J"  # ❌ ERROR! Strings are immutable

    Correct approach:
    text = "J" + text[1:]  # ✅ Creates new string "Jello"

    2️⃣ ESCAPE CHARACTERS:
    # Wrong: path = "C:\new folder"  # \n is newline!
    # Right: path = "C:\\new folder" or r"C:\new folder"

    Common escape sequences:
    \n → New line
    \t → Tab
    \\ → Backslash
    \" → Double quote
    \' → Single quote

    3️⃣ MIXING DATA TYPES:
    age = 25
    # Wrong: message = "I am " + age + " years old"
    # Right: message = "I am " + str(age) + " years old"
    # Better: message = f"I am {age} years old"

    💡 BEST PRACTICES:
    1. Use f-strings for formatting (Python 3.6+)
    2. Remember strings are IMMUTABLE
    3. Use .strip() to clean user input
    4. Prefer .join() for concatenating many strings
    5. Use raw strings (r"") for paths and regex
    "#,
    );
}

fn all_string_topics() {
    string_basics();
    string_indexing();
    string_operations();
    string_methods();
    string_formatting();
    string_errors();
}

static LESSONS: &[(&str, fn())] = &[
    ("1", string_basics),
    ("2", string_indexing),
    ("3", string_operations),
    ("4", string_methods),
    ("5", string_formatting),
    ("6", string_errors),
];

static SECTION: Section = Section {
    heading: &[
        "\n   💬 What are strings?",
        "\n💬 STRINGS: TEXT DATA IN PYTHON",
    ],
    intro: r#"
    🎯 WHAT ARE STRINGS?
    Strings are SEQUENCES OF CHARACTERS used to store and manipulate text.
    In Python, strings are IMMUTABLE (cannot be changed once created).

    🔧 CREATING STRINGS:
    • Single quotes: 'Hello'
    • Double quotes: "World"
    • Triple quotes: '''Multi-line strings''' or """Also multi-line"""
    "#,
    menu_heading: "\n📚 STRINGS TOPIC MENU:",
    menu_items: &[
        "   1. String Basics & Creation",
        "   2. Indexing & Slicing",
        "   3. String Operations",
        "   4. String Methods",
        "   5. String Formatting",
        "   6. Common Errors & Best Practices",
        "   7. All topics (Complete guide)",
        "   8. I'm done with strings (exit strings)",
    ],
    prompt: "\n🔹 Which string topic would you like to learn? (1-8/exit): ",
    low: 1,
    high: 8,
    all_choice: "7",
    all_done: "🎉 COMPLETE STRINGS GUIDE FINISHED!",
    all_lessons: all_string_topics,
    lessons: LESSONS,
    quit_choice: "8",
    quit_line: "\n✅ Exiting strings section...",
    continue_prompt: "\n🔹 Want to learn another string topic? (yes/no): ",
    practice_prompt: "\n🔹 Want to practice with strings? (yes/no): ",
    practice_topic: "Strings in Python",
    practice_success: "Excellent! You've learned comprehensive string handling in Python!",
};

pub fn teach() {
    sections::run(&SECTION);
}
