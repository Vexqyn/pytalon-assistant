//! Topic 13: Lists, ported from `topics_intermediate.py`.

use crate::app::reply::print_global_separator;
use crate::assistant::get_global_examples_valid_input;
use crate::console;

use super::sections::{self, Section};

fn list_basics() {
    print_global_separator();
    console::say("📘 PART 1: List Basics & Creation");
    print_global_separator();
    console::say(
        r#"
    📦 WHAT IS A LIST?
    A list is a COLLECTION that can hold multiple items in a single variable.
    Lists are ORDERED, CHANGEABLE (mutable), and allow DUPLICATE values.

    🎯 CREATING LISTS:
    empty_list = []                     # Empty list
    numbers = [1, 2, 3, 4, 5]           # List of integers
    fruits = ["apple", "banana", "cherry"] # List of strings
    mixed = [10, "hello", 3.14, True]   # Mixed data types

    🔑 KEY PROPERTIES:
    • Ordered – items have a defined order (index 0,1,2...)
    • Mutable – you can change, add, or remove items
    • Indexed – each item can be accessed by its position
    "#,
    );
    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see list examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n📝 LIST EXAMPLES:");
        console::say("   numbers = [1, 2, 3, 4, 5]");
        console::say("   fruits = ['apple', 'banana', 'cherry']");
        console::say("   mixed = [10, 'hello', 3.14, True]");
        console::say("   Type of numbers: list");
    }
}

fn list_indexing() {
    print_global_separator();
    console::say("📘 PART 2: Accessing Items – Indexing");
    print_global_separator();
    console::say(
        r#"
    🔢 INDEXING (Zero-based):
    List:      ["apple", "banana", "cherry", "date"]
    Index:       0        1         2        3
    Negative:   -4       -3        -2       -1

    🎯 ACCESSING ELEMENTS:
    fruits = ["apple", "banana", "cherry"]
    first = fruits[0]      # "apple"
    last = fruits[-1]      # "cherry"
    second = fruits[1]     # "banana"

    💡 REMEMBER: Index starts at 0, not 1!
    "#,
    );
    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see indexing examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   fruits = ['apple', 'banana', 'cherry', 'date']");
        console::say("   fruits[0] → 'apple'");
        console::say("   fruits[2] → 'cherry'");
        console::say("   fruits[-1] → 'date'");
        console::say("   fruits[-3] → 'banana'");
    }
}

fn list_slicing() {
    print_global_separator();
    console::say("📘 PART 3: Slicing Lists");
    print_global_separator();
    console::say(
        r#"
    🔪 SLICING SYNTAX:
    list[start:end:step]
    • start – index to begin (inclusive)
    • end   – index to stop (exclusive)
    • step  – interval (optional)

    🎯 EXAMPLES:
    numbers = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]

    numbers[2:5]   → [2, 3, 4]     # indices 2,3,4
    numbers[:4]    → [0, 1, 2, 3]  # from start to index 4 (exclusive)
    numbers[6:]    → [6, 7, 8, 9]  # from index 6 to end
    numbers[::2]   → [0, 2, 4, 6, 8]  # every 2nd element
    numbers[::-1]  → [9,8,7,6,5,4,3,2,1,0]  # reverse
    "#,
    );
    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see slicing examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   numbers = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]");
        console::say("   numbers[2:5] → [2, 3, 4]");
        console::say("   numbers[:4] → [0, 1, 2, 3]");
        console::say("   numbers[6:] → [6, 7, 8, 9]");
        console::say("   numbers[::2] → [0, 2, 4, 6, 8]");
        console::say("   numbers[::-1] → [9, 8, 7, 6, 5, 4, 3, 2, 1, 0]");
    }
}

fn list_methods() {
    print_global_separator();
    console::say("📘 PART 4: Common List Methods");
    print_global_separator();
    console::say(
        r#"
    🛠️ MUTATING METHODS (change the list):

    1. append(item)   – Adds an item to the END
    fruits = ["apple", "banana"]
    fruits.append("cherry")
    # fruits → ["apple", "banana", "cherry"]

    2. extend(iterable) – Adds multiple items from another list
    fruits.extend(["date", "elderberry"])
    # fruits → ["apple", "banana", "cherry", "date", "elderberry"]

    3. insert(index, item) – Inserts at a specific position
    fruits.insert(1, "blueberry")
    # fruits → ["apple", "blueberry", "banana", ...]

    4. remove(item)   – Removes the FIRST occurrence of an item
    fruits.remove("banana")
    # removes "banana"

    5. pop(index)     – Removes and returns item at index (default last)
    last = fruits.pop()        # removes and returns last item
    second = fruits.pop(1)     # removes item at index 1

    6. clear()        – Removes all items
    fruits.clear()    # []

    📊 OTHER USEFUL METHODS:
    • index(item) – returns the index of first occurrence
    • count(item) – counts how many times item appears
    • sort()      – sorts the list in place
    • reverse()   – reverses the list in place
    • copy()      – returns a shallow copy
    "#,
    );
    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see list methods in action? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n📝 METHOD EXAMPLES:");
        console::say("   Initial: ['apple', 'banana', 'cherry']");
        console::say("   After append('date'): ['apple', 'banana', 'cherry', 'date']");
        console::say(
            "   After insert(1, 'blueberry'): ['apple', 'blueberry', 'banana', 'cherry', 'date']",
        );
        console::say("   After remove('banana'): ['apple', 'blueberry', 'cherry', 'date']");
        console::say("   After pop(): ['apple', 'blueberry', 'cherry'] (removed 'date')");
        console::say("   After sort(): ['apple', 'blueberry', 'cherry']");
    }
}

fn list_operations() {
    print_global_separator();
    console::say("📘 PART 5: List Operations");
    print_global_separator();
    console::say(
        r#"
    ⚙️ CONCATENATION (+):
    list1 = [1, 2, 3]
    list2 = [4, 5, 6]
    combined = list1 + list2   # [1, 2, 3, 4, 5, 6]

    🔁 REPETITION (*):
    zeros = [0] * 5            # [0, 0, 0, 0, 0]
    pattern = [1, 2] * 3       # [1, 2, 1, 2, 1, 2]

    🔍 MEMBERSHIP (in / not in):
    fruits = ["apple", "banana", "cherry"]
    has_apple = "apple" in fruits      # True
    has_grape = "grape" in fruits      # False
    no_banana = "banana" not in fruits # False

    📏 LENGTH:
    length = len(fruits)       # number of items
    "#,
    );
    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see list operation examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("   a = [1, 2, 3], b = [4, 5, 6]");
        console::say("   a + b = [1, 2, 3, 4, 5, 6]");
        console::say("   [0] * 5 = [0, 0, 0, 0, 0]");
        console::say("   fruits = ['apple', 'banana', 'cherry']");
        console::say("   'banana' in fruits → True");
        console::say("   'grape' not in fruits → True");
        console::say("   len(fruits) = 3");
    }
}

fn list_looping() {
    print_global_separator();
    console::say("📘 PART 6: Looping Through Lists");
    print_global_separator();
    console::say(
        r#"
    🔁 ITERATING OVER LISTS:

    1. Loop through items directly:
    fruits = ["apple", "banana", "cherry"]
    for fruit in fruits:
        print(fruit)

    2. Loop with index using range() and len():
    for i in range(len(fruits)):
        print(f"{i}: {fruits[i]}")

    3. Loop with enumerate() (gives both index and value):
    for i, fruit in enumerate(fruits):
        print(f"{i}: {fruit}")

    🎯 EXAMPLE:
    numbers = [10, 20, 30, 40]
    total = 0
    for num in numbers:
        total += num
    print(f"Sum: {total}")   # Sum: 100
    "#,
    );
    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see looping examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n📝 LOOPING EXAMPLES:");
        console::say("   # Simple for loop:");
        console::say("      apple");
        console::say("      banana");
        console::say("      cherry");
        console::say("   # With enumerate:");
        console::say("      Index 0: apple");
        console::say("      Index 1: banana");
        console::say("      Index 2: cherry");
    }
}

fn list_comprehension() {
    print_global_separator();
    console::say("📘 PART 7: List Comprehension (Concise List Creation)");
    print_global_separator();
    console::say(
        r#"
    ✨ LIST COMPREHENSION – A Python superpower!
    Creates a new list by applying an expression to each item in an iterable.

    🔧 SYNTAX:
    new_list = [expression for item in iterable if condition]

    🎯 EXAMPLES:
    # Square numbers 0-9
    squares = [x**2 for x in range(10)]
    # [0, 1, 4, 9, 16, 25, 36, 49, 64, 81]

    # Even numbers from 0-9
    evens = [x for x in range(10) if x % 2 == 0]
    # [0, 2, 4, 6, 8]

    # Uppercase each fruit
    fruits = ["apple", "banana", "cherry"]
    upper_fruits = [fruit.upper() for fruit in fruits]
    # ["APPLE", "BANANA", "CHERRY"]

    # With condition
    numbers = [1, 2, 3, 4, 5]
    parity = ["even" if n % 2 == 0 else "odd" for n in numbers]
    # ["odd", "even", "odd", "even", "odd"]
    "#,
    );
    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see list comprehension examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   [x**2 for x in range(5)] → [0, 1, 4, 9, 16]");
        console::say("   [x for x in range(10) if x % 2 == 0] → [0, 2, 4, 6, 8]");
        console::say(
            "   [fruit.upper() for fruit in ['apple', 'banana', 'cherry']] → ['APPLE', 'BANANA', 'CHERRY']",
        );
    }
}

fn list_errors() {
    print_global_separator();
    console::say("📘 PART 8: Common Errors & Best Practices");
    print_global_separator();
    console::say(
        r#"
    ⚠️ COMMON MISTAKES:

    1️⃣ IndexError – accessing index that doesn't exist
    fruits = ["apple", "banana"]
    # print(fruits[2])  ❌ IndexError: list index out of range

    2️⃣ Modifying list while iterating (can skip items)
    # WRONG ❌
    for fruit in fruits:
        if fruit == "banana":
            fruits.remove(fruit)   # Dangerous!

    # CORRECT ✓
    fruits = [f for f in fruits if f != "banana"]

    3️⃣ Using '=' to copy a list (creates reference, not copy)
    original = [1, 2, 3]
    copy = original       # Both point to same list!
    copy.append(4)
    # original now also [1,2,3,4]   😲

    # Use copy() or slicing for a true copy:
    proper_copy = original.copy()
    proper_copy = original[:]

    4️⃣ Forgetting that list methods modify in-place
    fruits = ["apple", "banana"]
    result = fruits.append("cherry")   # result is None! append returns None
    print(result)   # None
    # fruits is modified: ["apple", "banana", "cherry"]

    💡 BEST PRACTICES:
    • Use meaningful variable names (student_grades, not lst)
    • Prefer list comprehension for simple transformations
    • Use .append() and .extend() to add items
    • Use .pop() to remove by index, .remove() by value
    • Copy lists explicitly when you need independence
    "#,
    );
    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see common errors demonstrated? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n📝 COPY EXAMPLE:");
        console::say("   original after wrong_copy.append(4): [1, 2, 3, 4]");
        console::say("   right_copy after original.copy(): [1, 2, 3]");
    }
}

fn all_list_topics() {
    list_basics();
    list_indexing();
    list_slicing();
    list_methods();
    list_operations();
    list_looping();
    list_comprehension();
    list_errors();
}

static LESSONS: &[(&str, fn())] = &[
    ("1", list_basics),
    ("2", list_indexing),
    ("3", list_slicing),
    ("4", list_methods),
    ("5", list_operations),
    ("6", list_looping),
    ("7", list_comprehension),
    ("8", list_errors),
];

static SECTION: Section = Section {
    heading: &[
        "\n   📋 What are lists?",
        "\n📋 LISTS: POWERFUL COLLECTIONS IN PYTHON",
    ],
    intro: r#"
    🎯 WHAT ARE LISTS?
    Lists are ordered, mutable collections that can hold any data type.
    They are one of Python's most versatile and commonly used data structures.

    🔑 KEY FEATURES:
    • Ordered – items keep their position
    • Mutable – you can change, add, remove items
    • Indexable – access by position (0,1,2...)
    • Slicable – extract portions
    • Iterable – loop through items
    • Heterogeneous – can mix types
    "#,
    menu_heading: "\n📚 LISTS TOPIC MENU:",
    menu_items: &[
        "   1. List Basics & Creation",
        "   2. Accessing Items (Indexing)",
        "   3. Slicing Lists",
        "   4. List Methods (append, extend, insert, remove, pop)",
        "   5. List Operations (concatenation, repetition, membership)",
        "   6. Looping Through Lists",
        "   7. List Comprehension (bonus)",
        "   8. Common Errors & Best Practices",
        "   9. All topics (Complete guide)",
        "   10. I'm done with lists (exit)",
    ],
    prompt: "\n🔹 Which list topic would you like to learn? (1-10/exit): ",
    low: 1,
    high: 10,
    all_choice: "9",
    all_done: "🎉 COMPLETE LISTS GUIDE FINISHED!",
    all_lessons: all_list_topics,
    lessons: LESSONS,
    quit_choice: "10",
    quit_line: "\n✅ Exiting lists section...",
    continue_prompt: "\n🔹 Want to learn another list topic? (yes/no): ",
    practice_prompt: "\n🔹 Want to practice with lists? (yes/no): ",
    practice_topic: "Lists in Python",
    practice_success: "Excellent! You've learned how to work with lists in Python!",
};

pub fn teach() {
    sections::run(&SECTION);
}
