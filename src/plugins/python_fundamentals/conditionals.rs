//! Topic 12: Conditional statements, ported from `topics_intermediate.py`.

use crate::app::reply::print_global_separator;
use crate::assistant::get_global_examples_valid_input;
use crate::console;

use super::sections::{self, Section};

fn conditionals_basics() {
    print_global_separator();
    console::say("📘 PART 1: IF Statements - The Basics");
    print_global_separator();

    console::say(
        r#"
    🤔 WHAT ARE CONDITIONAL STATEMENTS?
    Conditional statements are Python's DECISION-MAKERS! They allow
    your program to choose different paths based on conditions.

    🎯 THE 'if' STATEMENT (The Gatekeeper):
    syntax:
    if condition:
        # Code block executes ONLY if condition is True

    💡 EXAMPLE:
    temperature = 30

    if temperature > 25:
        print("It's hot outside!")
    # Output: "It's hot outside!" (since 30 > 25)

    🔑 KEY POINTS:
    • Conditions evaluate to True or False
    • Indentation (4 spaces) is MANDATORY
    • Code runs ONLY when condition is True
    • Think of it as: "IF this is true, THEN do this"
    "#,
    );

    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see more if examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n📝 IF STATEMENT EXAMPLES:");
        console::say("   # Check if user is old enough to drive");
        console::say("   age = 18");
        console::say("   if age >= 16:");
        console::say("       print('You can get a driver\\'s license!')");
        console::say("   # Output: You can get a driver's license!");
        console::say("");
        console::say("   # Check if a number is positive");
        console::say("   number = 5");
        console::say("   if number > 0:");
        console::say("       print(f'{number} is positive')");
        console::say("   # Output: 5 is positive");
    }
}

fn if_else() {
    print_global_separator();
    console::say("📘 PART 2: If-Else Statements - Two Paths");
    print_global_separator();

    console::say(
        r#"
    🎯 THE 'if-else' STATEMENT (The Fork in the Road):
    syntax:
    if condition:
        # Code block if condition is True
    else:
        # Code block if condition is False

    💡 REAL-LIFE ANALOGY:
    Like a coin flip: HEADS → do this, TAILS → do that!

    🔧 EXAMPLE:
    password = "python123"

    if password == "python123":
        print("Access granted! ✅")
    else:
        print("Access denied! ❌")

    🎮 PRACTICAL USE:
    # Check voting eligibility
    age = 17

    if age >= 18:
        print("You can vote in elections!")
    else:
        print(f"Wait {18 - age} more years to vote.")
    "#,
    );

    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see if-else examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n📝 IF-ELSE EXAMPLES:");
        console::say("   # Check if number is even or odd");
        console::say("   num = 7");
        console::say("   if num % 2 == 0:");
        console::say("       print(f'{num} is even')");
        console::say("   else:");
        console::say("       print(f'{num} is odd')");
        console::say("   # Output: 7 is odd");
        console::say("");
        console::say("   # Temperature check");
        console::say("   temp = 15");
        console::say("   if temp > 20:");
        console::say("       print('Wear shorts! 🩳')");
        console::say("   else:");
        console::say("       print('Wear a jacket! 🧥')");
        console::say("   # Output: Wear a jacket! 🧥");
    }
}

fn elif() {
    print_global_separator();
    console::say("📘 PART 3: Elif Statements - Multiple Paths");
    print_global_separator();

    console::say(
        r#"
    🎯 THE 'if-elif-else' STATEMENT (The Menu):
    syntax:
    if condition1:
        # Code for condition1
    elif condition2:
        # Code for condition2
    elif condition3:
        # Code for condition3
    else:
        # Code if none are True

    💡 REAL-LIFE ANALOGY:
    Like a RESTAURANT MENU:
    • IF you want pizza → order pizza
    • ELIF you want burger → order burger
    • ELIF you want salad → order salad
    • ELSE → order water 😢

    🔧 IMPORTANT:
    • Python checks conditions IN ORDER
    • Stops at the FIRST True condition
    • 'elif' can be used multiple times
    • 'else' is optional

    🎮 EXAMPLE:
    score = 85

    if score >= 90:
        grade = 'A'
    elif score >= 80:
        grade = 'B'
    elif score >= 70:
        grade = 'C'
    elif score >= 60:
        grade = 'D'
    else:
        grade = 'F'

    print(f"Score: {score}, Grade: {grade}")  # Score: 85, Grade: B
    "#,
    );

    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see elif examples? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n📝 ELIF EXAMPLES:");
        console::say("   # Traffic light system");
        console::say("   light = 'yellow'");
        console::say("   if light == 'red':");
        console::say("       print('STOP! 🛑')");
        console::say("   elif light == 'yellow':");
        console::say("       print('SLOW DOWN! ⚠️')");
        console::say("   elif light == 'green':");
        console::say("       print('GO! 🟢')");
        console::say("   else:");
        console::say("       print('Invalid light color')");
        console::say("   # Output: SLOW DOWN! ⚠️");
        console::say("");
        console::say("   # Day of week check");
        console::say("   day = 'Saturday'");
        console::say("   if day == 'Saturday' or day == 'Sunday':");
        console::say("       print('It\\'s the weekend! 🎉')");
        console::say("   elif day == 'Friday':");
        console::say("       print('TGIF! Almost weekend! 📅')");
        console::say("   else:");
        console::say("       print('Time to work! 💼')");
        console::say("   # Output: It's the weekend! 🎉");
    }
}

fn nested_conditionals() {
    print_global_separator();
    console::say("📘 PART 4: Nested Conditionals - Decisions Within Decisions");
    print_global_separator();

    console::say(
        r#"
    🎯 NESTED CONDITIONALS:
    Putting if statements INSIDE other if statements.

    💡 REAL-LIFE ANALOGY:
    Like applying for a job:
    • IF you have degree
        • IF you have experience → Get senior position
        • ELSE → Get junior position
    • ELSE → No interview 😢

    🔧 EXAMPLE:
    age = 25
    has_license = True

    if age >= 18:
        print("You are old enough!")
        if has_license:
            print("You can drive a car! 🚗")
        else:
            print("Get your license first! 📝")
    else:
        print(f"Wait {18 - age} years to drive.")

    ⚠️ IMPORTANT:
    • Keep nesting levels LIMITED (3-4 max)
    • Deep nesting = Hard to read code
    • Consider using logical operators (and/or) instead
    "#,
    );

    let examples_choice = get_global_examples_valid_input(
        "\n🔹 Want to see nested conditionals examples? (yes/no): ",
    );
    if examples_choice == "yes" {
        console::say("\n📝 NESTED CONDITIONALS EXAMPLES:");
        console::say("   # Restaurant ordering system");
        console::say("   hungry = True");
        console::say("   has_money = True");
        console::say("   ");
        console::say("   if hungry:");
        console::say("       print('Looking for food... 🍽️')");
        console::say("       if has_money:");
        console::say("           print('Going to a restaurant! 🍜')");
        console::say("       else:");
        console::say("           print('Cooking at home! 🏠')");
        console::say("   else:");
        console::say("       print('Not hungry, maybe later! 😴')");
        console::say("");
        console::say("   # Login system");
        console::say("   username = 'student'");
        console::say("   password = 'python123'");
        console::say("   ");
        console::say("   if username == 'student':");
        console::say("       print('Username correct! ✓')");
        console::say("       if password == 'python123':");
        console::say("           print('Access granted! Welcome! 🎉')");
        console::say("       else:");
        console::say("           print('Wrong password! ❌')");
        console::say("   else:");
        console::say("       print('Username not found! ❌')");
    }
}

fn conditional_operators() {
    print_global_separator();
    console::say("📘 PART 5: Combining Conditions - AND, OR, NOT");
    print_global_separator();

    console::say(
        r#"
    🎯 COMBINING MULTIPLE CONDITIONS:
    Use logical operators to check multiple conditions at once.

    🔧 LOGICAL OPERATORS IN CONDITIONALS:

    and → ALL conditions must be True
    if age >= 18 and has_id:
        print("Can enter club")

    or → AT LEAST ONE condition must be True
    if day == 'Saturday' or day == 'Sunday':
        print("Weekend! 🎉")

    not → REVERSES the condition
    if not is_raining:
        print("Go for a walk! ☀️")

    💡 REAL EXAMPLES:
    # Scholarship eligibility
    gpa = 3.5
    family_income = 40000
    is_first_gen = True

    if gpa >= 3.0 and family_income < 50000:
        print("Eligible for need-based scholarship!")

    if is_first_gen or gpa >= 3.8:
        print("Eligible for merit scholarship!")

    # Weekend shopping
    is_weekend = True
    has_coupon = False

    if is_weekend or has_coupon:
        print("Let's go shopping! 🛍️")
    else:
        print("Wait for weekend or coupon! ⏰")
    "#,
    );

    let examples_choice = get_global_examples_valid_input(
        "\n🔹 Want to see combined conditions examples? (yes/no): ",
    );
    if examples_choice == "yes" {
        console::say("\n📝 COMBINED CONDITIONS EXAMPLES:");
        console::say("   # Movie ticket pricing");
        console::say("   age = 12");
        console::say("   is_student = True");
        console::say("   ");
        console::say("   if age < 5:");
        console::say("       price = 'Free'");
        console::say("   elif age < 18 or is_student:");
        console::say("       price = 'Discounted ($8)'");
        console::say("   else:");
        console::say("       price = 'Regular ($12)'");
        console::say("   print(f'Price: {price}')");
        console::say("   # Output: Price: Discounted ($8)");
        console::say("");
        console::say("   # Weather decision maker");
        console::say("   is_raining = False");
        console::say("   is_sunny = True");
        console::say("   temperature = 25");
        console::say("   ");
        console::say("   if not is_raining and temperature > 20:");
        console::say("       print('Perfect day for outdoor activities! ☀️')");
        console::say("   elif is_raining or temperature < 10:");
        console::say("       print('Better stay indoors! 🏠')");
        console::say("   else:");
        console::say("       print('Maybe a light jacket is enough 🧥')");
    }
}

fn common_mistakes() {
    print_global_separator();
    console::say("📘 PART 6: Common Mistakes & Best Practices");
    print_global_separator();

    console::say(
        r#"
    ⚠️ COMMON MISTAKES:

    1️⃣ INDENTATION ERRORS:
    # WRONG ❌
    if age >= 18:
    print("Adult")  # Indentation error!

    # CORRECT ✓
    if age >= 18:
        print("Adult")

    2️⃣ USING = INSTEAD OF ==:
    # WRONG ❌ (Assignment, not comparison)
    if age = 18:
        print("You are 18")

    # CORRECT ✓
    if age == 18:
        print("You are 18")

    3️⃣ FORGETTING COLON:
    # WRONG ❌
    if age >= 18
        print("Adult")

    # CORRECT ✓
    if age >= 18:
        print("Adult")

    4️⃣ WRONG INDENTATION LEVEL:
    # WRONG ❌ (Mixing spaces and tabs)
    if condition:
      print("4 spaces")
     print("Mixed spaces")  # Inconsistent!

    5️⃣ LOGICAL OPERATOR CONFUSION:
    # WRONG ❌ (This is always True!)
    if age == 18 or 21:
        print("Age is 18 or 21")

    # CORRECT ✓
    if age == 18 or age == 21:
        print("Age is 18 or 21")

    💡 BEST PRACTICES:
    1. Always use 4 spaces for indentation
    2. Keep conditions simple and readable
    3. Use parentheses for complex conditions
    4. Limit nesting depth (max 3-4 levels)
    5. Use elif for mutually exclusive conditions
    6. Consider using dictionaries for many conditions
    7. Write conditions that read like English
    "#,
    );

    let examples_choice =
        get_global_examples_valid_input("\n🔹 Want to see examples of best practices? (yes/no): ");
    if examples_choice == "yes" {
        console::say("\n📝 BEST PRACTICE EXAMPLES:");
        console::say("   # Good: Readable condition");
        console::say("   is_eligible = age >= 18 and has_license and not is_suspended");
        console::say("   if is_eligible:");
        console::say("       print('Can drive')\n");
        console::say("   # Better: Using parentheses for clarity");
        console::say("   if (age >= 18) and (has_license) and (not is_suspended):");
        console::say("       print('Can drive')\n");
        console::say("   # Using dictionary instead of many elifs");
        console::say("   day = 'Monday'");
        console::say("   schedules = {");
        console::say("       'Monday': 'Meeting at 10 AM',");
        console::say("       'Tuesday': 'Workshop at 2 PM',");
        console::say("       'Wednesday': 'No events'");
        console::say("   }");
        console::say("   print(schedules.get(day, 'No schedule found'))");
    }
}

fn all_conditional_topics() {
    conditionals_basics();
    if_else();
    elif();
    nested_conditionals();
    conditional_operators();
    common_mistakes();
}

static LESSONS: &[(&str, fn())] = &[
    ("1", conditionals_basics),
    ("2", if_else),
    ("3", elif),
    ("4", nested_conditionals),
    ("5", conditional_operators),
    ("6", common_mistakes),
];

static SECTION: Section = Section {
    heading: &[
        "\n   🤔 What are conditional statements?",
        "\n🤔 CONDITIONAL STATEMENTS: CODE'S DECISION-MAKERS",
    ],
    intro: r#"
    🎯 WHAT ARE THEY?
    Conditional statements allow your code to MAKE DECISIONS
    and execute different blocks of code based on conditions.

    🔧 THE DECISION-MAKING TOOLKIT:
    if     → Executes block if condition is True
    elif   → Checks another condition if previous was False
    else   → Executes block if all previous conditions were False

    🔑 IMPORTANT NOTE:
    Indentation is CRUCIAL in Python to define code blocks!
    "#,
    menu_heading: "\n📚 CONDITIONAL STATEMENTS TOPIC MENU:",
    menu_items: &[
        "   1. IF Statements - The Basics",
        "   2. If-Else Statements - Two Paths",
        "   3. Elif Statements - Multiple Paths",
        "   4. Nested Conditionals - Decisions Within Decisions",
        "   5. Combining Conditions - AND, OR, NOT",
        "   6. Common Mistakes & Best Practices",
        "   7. All topics (Complete guide)",
        "   8. I'm done with conditionals (exit)",
    ],
    prompt: "\n🔹 Which conditional topic would you like to learn? (1-8/exit): ",
    low: 1,
    high: 8,
    all_choice: "7",
    all_done: "🎉 COMPLETE CONDITIONAL STATEMENTS GUIDE FINISHED!",
    all_lessons: all_conditional_topics,
    lessons: LESSONS,
    quit_choice: "8",
    quit_line: "\n✅ Exiting conditional statements section...",
    continue_prompt: "\n🔹 Want to learn another conditional topic? (yes/no): ",
    practice_prompt: "\n🔹 Want to practice with conditional statements? (yes/no): ",
    practice_topic: "Conditional statements",
    practice_success: "Excellent! You've learned comprehensive conditional statements in Python!",
};

pub fn teach() {
    sections::run(&SECTION);
}
