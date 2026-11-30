//! Lessons 7, 8, 9 and 11, ported line for line from `topics_intermediate.py`.

use crate::app::interactive::offer_practice;
use crate::app::reply::print_global_separator;
use crate::assistant::get_global_examples_valid_input;
use crate::console;

pub fn type_conversion() {
    print_global_separator();
    console::say("7. Type Conversion in Python:");
    console::say("\n   🔄 What is type conversion?");
    console::say("\n🔄 TYPE CONVERSION: CHANGING DATA TYPES");
    print_global_separator();

    console::say(
        r#"
    🎯 WHAT IS IT?
    Type conversion is changing a variable from 
    one DATA TYPE to another.

    📋 TWO TYPES OF CONVERSION:

    1️⃣ IMPLICIT CONVERSION (Automatic)
    Python does it automatically when needed.

    Example:
    num_int = 10      # Integer
    num_float = 5.5   # Float
    result = num_int + num_float  # Python converts 10 → 10.0
    print(result)     # Output: 15.5 (Float)

    2️⃣ EXPLICIT CONVERSION (Manual)
    YOU control it using functions.

    🔧 EXPLICIT CONVERSION FUNCTIONS:
    int()     → Converts to INTEGER
    float()   → Converts to FLOAT  
    str()     → Converts to STRING
    bool()    → Converts to BOOLEAN

    💻 EXAMPLES:
    # String to Integer
    age_str = "25"
    age_int = int(age_str)      # "25" → 25

    # Integer to String  
    score = 95
    score_str = str(score)      # 95 → "95"

    # Float to Integer (cuts decimal)
    price = 19.99
    price_int = int(price)      # 19.99 → 19

    💡 PRACTICAL USE:
    • User input is ALWAYS string → Convert to numbers
    • Calculations need numbers → Convert strings
    • Display numbers in text → Convert to strings

    ⚠️ COMMON ERRORS:
    int("hello")   # ❌ Error: Can't convert text to number!
    int("10.5")    # ❌ Error: Use float() first!
    "#,
    );

    print_global_separator();
    console::say("Implicit = Python decides, Explicit = YOU decide!");
    print_global_separator();

    offer_practice(
        "\n🔹 Want to practice with type conversion? (yes/no): ",
        "Type conversion",
        "Great! You learned about type conversion!",
    );
}

pub fn input_function() {
    print_global_separator();
    console::say("8. Input Function in Python:");
    console::say("\n   🖊️ What is the input function?");
    console::say("\n🖊️ INPUT FUNCTION: GETTING USER DATA");
    print_global_separator();

    console::say(
        r#"
    🎯 WHAT IS IT?
    The input() function allows your program to 
    TAKE INPUT from the user during execution.

    🔧 HOW TO USE IT:
    syntax: variable = input("Prompt message: ")

    💡 EXAMPLE USAGE:
    name = input("Enter your name: ")   # User types their name
    print("Hello, " + name + "!")        # Greets the user

    age = input("Enter your age: ")      # User types their age
    age_next_year = int(age) + 1         # Convert to int and add 1
    print("Next year, you will be " + str(age_next_year) + " years old.")

    🔑 IMPORTANT NOTE:
    The input() function ALWAYS returns a STRING.
    Convert to other types (int, float) as needed!

    ⚠️ COMMON MISTAKES:
    age = input("Enter your age: ")
    next_age = age + 1   # ❌ Error: Can't add int to str!

    Correct way:
    age = int(input("Enter your age: "))
    next_age = age + 1   # ✅ Works perfectly!
    "#,
    );

    print_global_separator();
    console::say("Input function makes your program INTERACTIVE!");
    print_global_separator();

    offer_practice(
        "\n🔹 Want to practice with input function? (yes/no): ",
        "Input function",
        "Great! You learned about the input function!",
    );
}

pub fn comments() {
    print_global_separator();
    console::say("9. Comments in Python:");
    console::say("\n   📝 What are comments?");
    console::say("\n📝 COMMENTS: EXPLAINING YOUR CODE");
    print_global_separator();

    console::say(
        r#"
    🎯 WHAT ARE THEY?
    Comments are notes in your code that are ignored by Python.
    They help explain what your code does.

    🔧 HOW TO WRITE THEM:
    # This is a single-line comment
    # You can write anything here

    ''' This is a multi-line comment
    You can write multiple lines here
    Python will ignore all of them '''

    💡 EXAMPLES:
    # This program calculates the area of a rectangle
    length = 10
    width = 5
    area = length * width  # Calculate area

    🔑 TIPS:
    • Use comments to explain complex logic
    • Comment out code you want to test later
    • Keep comments up-to-date with your code

    ⚠️ COMMON MISTAKES:
    Don't over-comment simple lines!
    "#,
    );

    print_global_separator();
    console::say("Comments help OTHERS (and FUTURE YOU) understand your code!");
    print_global_separator();

    offer_practice(
        "\n🔹 Want to practice with comments? (yes/no): ",
        "Comments in Python",
        "Great! You learned about comments!",
    );
}

pub fn data_types() {
    print_global_separator();
    console::say("11. Data Types in Python:");
    console::say("\n   📊 What are data types?");
    console::say("\n📊 DATA TYPES: CATEGORIES OF VALUES");
    print_global_separator();

    console::say(
        r#"
    🎯 WHAT ARE THEY?
    Data types classify the kind of value a variable holds.
    They determine what operations can be performed on that value.

    🔧 COMMON DATA TYPES:
    1️⃣ int     → Integer numbers (e.g., 42, -5, 0)
    2️⃣ float   → Decimal numbers (e.g., 3.14, -0.001, 2.0)
    3️⃣ str     → Text/strings (e.g., "Hello", 'Python', "123")
    4️⃣ bool    → Boolean values (True or False)
    5️⃣ list    → Collection of items (e.g., [1, 2, 3])
    6️⃣ tuple   → Immutable collection (e.g., (1, 2, 3))
    7️⃣ dict    → Key-value pairs (e.g., {"name": "Alice"})

    💡 EXAMPLES:
    age = 30              # int
    price = 19.99         # float
    name = "Alice"        # str
    is_student = True     # bool
    scores = [85, 90, 78] # list
    colors = ("red", "blue") # tuple
    person = {"name": "Bob", "age": 25} # dict

    🔑 KEY POINTS:
    • Use type() to check data type
    • Different types support different operations
    • Strings and numbers cannot be directly added
    • Lists are mutable (can change), tuples are immutable
    "#,
    );

    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see examples of data types? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n   age = 30 (Type: int)");
        console::say("   price = 19.99 (Type: float)");
        console::say("   name = \"Alice\" (Type: str)");
        console::say("   is_student = True (Type: bool)");
        console::say("   scores = [85, 90, 78] (Type: list)");
    }

    offer_practice(
        "\n🔹 Want to practice with data types? (yes/no): ",
        "Data types in Python",
        "Great! You've learned about different data types in Python!",
    );
}
