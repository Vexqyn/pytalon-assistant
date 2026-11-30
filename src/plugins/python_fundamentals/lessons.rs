//! Lessons 1-6, ported line for line from `topics_basic.py`.

use crate::app::interactive::offer_practice;
use crate::app::reply::print_global_separator;
use crate::assistant::get_global_examples_valid_input;
use crate::console;

pub fn hello_world() {
    print_global_separator();
    console::say("1. Hello World Example:");
    console::say("   print(\"Hello, World!\")");

    print_global_separator();
    console::say("🖨️ THE 'HELLO WORLD' PROGRAM");
    console::say(
        r#"
            🌍 WHAT IS HELLO WORLD?
            This is the TRADITIONAL first program everyone writes
            when learning a new programming language.
            
            ✨ WHY DO WE START WITH IT?
            • It's SIMPLE: Just one line of code
            • It's EXCITING: You see immediate results
            • It's FOUNDATIONAL: Teaches the most basic command
            
            🔧 BREAKDOWN:
            print() = Your CODE'S MOUTH that speaks to the screen
            "Hello, World!" = The WORDS you want to say
            Parentheses () = Holds what you want to print
            
            💡 THINK OF IT AS:
            Your computer is a QUIET ROBOT 🤖
            print() is the SPEAKER 🔊 you install
            "Hello, World!" is its FIRST WORDS 👶
            
            🎬 THE MAGIC MOMENT:
            When you run this, your silent computer 
            suddenly SPEAKS to you for the first time!
            "#,
    );

    let see_example =
        get_global_examples_valid_input("\nWant to see the code breakdown? (yes/no): ");
    if see_example == "yes" {
        console::say("\n📝 CODE EXAMPLE:");
        console::say("   print(\"Hello, World!\")");
        console::say("   ↑         ↑");
        console::say("   Command   Message");
    } else {
        console::say("Skipping code breakdown...");
    }
    print_global_separator();
    console::say("You can try it whenever you want! Just type: print('Your Name Here')");
    print_global_separator();

    offer_practice(
        "\n🔹 Want to practice with Hello World? (yes/no): ",
        "Hello World",
        "Awesome! You've learned how to print text in Python.",
    );
}

pub fn functions() {
    print_global_separator();
    console::say("2. Functions in Python:");

    console::say("\n   📦 What are functions?");
    console::say("\n🤖 FUNCTIONS = YOUR CODING ASSISTANTS");
    print_global_separator();
    console::say(
        r#"
            🎯 WHAT ARE FUNCTIONS?
            Functions are like TRAINED ASSISTANTS in your code. They are:
            - BLOCKS OF CODE that do a SPECIFIC JOB
            - REUSABLE: Call them anytime you need to do a specific task
            - PARAMETERIZED: They can take INPUTS to work with
            - RETURN VALUES: They can GIVE BACK OUTPUTS after processing
            
            • ONE-TIME TRAINING: Teach them a skill once
            • LIFETIME SERVICE: Use that skill forever
            • TIME TRAVEL: Save hours of repeating work
            
            🍞 REAL-LIFE EXAMPLE: TOASTER
            1. You BUY a toaster (create function)
            2. You PUT in bread (give input)
            3. Toaster DOES its magic (process inside)
            4. You GET toast (receive output)
            
            🔧 IN PROGRAMMING:
            - CREATE function once with 'def'
            - GIVE it data to work with (parameters)
            - GET back results (return value)
            - USE it anytime, anywhere!
            "#,
    );
    console::say("\n💡 REMEMBER: If you do something MORE THAN ONCE,");
    console::say("             make it a FUNCTION!");

    let see_example =
        get_global_examples_valid_input("\nWant to see a function example? (yes/no): ");
    if see_example == "yes" {
        console::say("\n   🔧 Function Example:");
        console::say("   def greet(name):");
        console::say("       return f'Hello, {name}!'");
        console::say("   ");
        console::say("   # Using the function:");
        console::say("   print(greet('Alice'))");
        console::say("   # Output: Hello, Alice!");
    } else {
        console::say("Skipping example...");
    }

    offer_practice(
        "\n🔹 Want to practice with functions? (yes/no): ",
        "Functions",
        "Awesome! You've learned about functions and how to create and use them.",
    );
}

pub fn variables() {
    print_global_separator();
    console::say("3. Variables in Python:");

    console::say("\n   🏷️ What are variables?");
    console::say("\n📦 VARIABLES: YOUR CODE'S STORAGE BOXES");
    print_global_separator();
    console::say(
        r#"
            🎯 WHAT ARE VARIABLES?
            Variables are like LABELED STORAGE BOXES 📦
            You put things in them, give them a NAME TAG,
            and find them later using the name!
            
            🏪 REAL-LIFE EXAMPLE: SUPERMARKET LOCKERS
            1. You put your bag in a locker (STORE value)
            2. You get a ticket with number 42 (VARIABLE name)
            3. Later, show ticket 42 (USE variable)
            4. Get your bag back (RETRIEVE value)
            
            🔑 KEY IDEA: 
            The LOCKER NUMBER is the VARIABLE NAME (age, name, score)
            The BAG INSIDE is the VARIABLE VALUE (18, "Ali", 95.5)
            
            📊 TYPES OF BOXES (DATA TYPES):
            • 📝 STRING BOX: For text → name = "Qasim"
            • 🔢 INTEGER BOX: For whole numbers → age = 18  
            • 📐 FLOAT BOX: For decimals → height = 5.9
            • ✅ BOOLEAN BOX: For True/False → is_student = True
            
            💡 WHY USE VARIABLES?
            1. REUSE DATA: Store once, use many times
            2. CLARITY: Descriptive names explain themselves
            3. FLEXIBILITY: Change value in one place
            4. ORGANIZATION: Keeps your code tidy
            "#,
    );

    let see_examples =
        get_global_examples_valid_input("\nWant to see variable examples? (yes/no): ");
    if see_examples == "yes" {
        console::say("\n📝 REAL EXAMPLE:");
        console::say("   name = 'Muhammad Qasim'   ← STRING variable");
        console::say("   age = 18                   ← INTEGER variable");
        console::say("   score = 95.5               ← FLOAT variable");
        console::say("   passed = True              ← BOOLEAN variable");
    } else {
        console::say("Skipping examples...");
    }
    print_global_separator();
    console::say("ALWAYS REMEMBER VARIABLES SO, YOU DON'T HAVE TO!");
    print_global_separator();

    offer_practice(
        "\n🔹 Want to practice with variables? (yes/no): ",
        "Variables",
        "Great job! You've learned about variables and their types.",
    );
}

pub fn relational_operators() {
    print_global_separator();
    console::say("4. Relational Operators in Python:");

    console::say("\n   🔍 What are relational operators?");
    console::say("\n🔍 RELATIONAL OPERATORS: CODE'S COMPARISON TOOLS");
    print_global_separator();
    console::say(
        r#"
            🎯 WHAT ARE THEY?
            These are CODE'S QUESTION WORKS that compare values
            and answer with TRUE 👍 or FALSE 👎
            
            👨‍🏫 THINK LIKE A TEACHER GRADING PAPERS:
            • Is score1 EQUAL TO score2? (==)
            • Is Ali's height GREATER THAN Sara's? (>)
            • Is age1 LESS THAN age2? (<)
            
            🔧 THE COMPARISON TOOLKIT:
            ==  EQUAL TO           → "Are these TWINS?" 👯
            !=  NOT EQUAL TO       → "Are they DIFFERENT?" 🚫
            >   GREATER THAN       → "Who is TALLER?" 📏
            <   LESS THAN          → "Who is YOUNGER?" 👶
            >=  GREATER OR EQUAL   → "Passing grade OR higher?" 🎓
            <=  LESS OR EQUAL      → "Child ticket age limit?" 🎫
            
            🎮 REAL-LIFE DECISIONS:
            • CAN YOU VOTE? → age >= 18
            • IS THE DOOR LOCKED? → door_status == "locked"
            • IS THE CUP FULL? → water_level >= cup_capacity
            
            💡 SECRET: Computers are DUMB at thinking
            but SMART at COMPARING! These operators 
            give computers DECISION-MAKING POWER!
            "#,
    );

    let see_examples =
        get_global_examples_valid_input("\nWant to see practical examples? (yes/no): ");
    if see_examples == "yes" {
        console::say("\n📝 PRACTICAL EXAMPLES:");
        console::say("   age = 18");
        console::say("   can_vote = age >= 18      # True ✓");
        console::say("   is_minor = age < 18       # False ✗");
        console::say("   is_teenager = age >= 13 and age <= 19  # True ✓");
    } else {
        console::say("Skipping examples...");
    }
    print_global_separator();
    console::say("EVERY 'IF' DECISION USES THESE OPERATORS!");
    print_global_separator();

    offer_practice(
        "\n🔹 Want to practice with relational operators? (yes/no): ",
        "Relational operators",
        "Great! You've learned about relational operators and how to compare values.",
    );
}

pub fn assignment_operators() {
    print_global_separator();
    console::say("5. Assignment Operators in Python:");

    console::say("\n   📝 What are assignment operators?");
    console::say("\n📝 ASSIGNMENT OPERATORS: CODE'S VALUE ASSIGNERS");
    print_global_separator();
    console::say(
        r#"
            🎯 WHAT ARE THEY?
            Assignment operators are used to ASSIGN VALUES
            to VARIABLES in your code.
            
            🔧 THE ASSIGNMENT TOOLKIT:
            =    SIMPLE ASSIGNMENT       → x = 5          # Assigns 5 to x
            +=   ADD AND ASSIGN          → x += 3         # x = x + 3
            -=   SUBTRACT AND ASSIGN     → x -= 2         # x = x - 2
            *=   MULTIPLY AND ASSIGN     → x *= 4         # x = x * 4
            /=   DIVIDE AND ASSIGN       → x /= 2         # x = x / 2
            %=   MODULUS AND ASSIGN      → x %= 3         # x = x % 3
            //=  FLOOR DIVIDE AND ASSIGN → x //= 2        # x = x // 2
            **=  EXPONENTIATE AND ASSIGN → x **= 3        # x = x ** 3
            
            💡 EXAMPLE USAGE:
            x = 10
            x += 5    # Now x = 15
            x *= 2    # Now x = 30
            print(x)  # Output: 30
            
            🔑 SIMPLE RULE:
            These are SHORTCUTS for updating variables!
            "#,
    );
    print_global_separator();
    console::say("Assignment operators make your code SHORTER!");
    print_global_separator();

    offer_practice(
        "\n🔹 Want to practice with assignment operators? (yes/no): ",
        "Assignment operators",
        "Great! You learned about assignment operators!",
    );
}

pub fn logical_operators() {
    print_global_separator();
    console::say("6. Logical Operators in Python:");

    console::say("\n   🤔 What are logical operators?");
    console::say("\n🤔 LOGICAL OPERATORS: CODE'S THINKING TOOLS");
    print_global_separator();
    console::say(
        r#"
            🎯 WHAT ARE THEY?
            Logical operators help your code MAKE DECISIONS
            by combining multiple conditions.
            
            🔧 THE LOGICAL TOOLKIT:
            and  LOGICAL AND       → True if BOTH conditions are True
            or   LOGICAL OR        → True if AT LEAST ONE condition is True
            not  LOGICAL NOT       → Inverts the truth value
            
            💡 EXAMPLE USAGE:
            age = 20
            has_id = True
            
            # Check if eligible to enter club
            can_enter = (age >= 18) and has_id   # True ✓
            
            # Check if eligible for discount
            is_student = False
            eligible_discount = (age < 18) or is_student  # False ✗
            
            # Invert a condition
            is_not_adult = not (age >= 18)  # False ✗
            
            🔑 SIMPLE RULE:
            Use logical operators to COMBINE CONDITIONS!
            "#,
    );
    print_global_separator();
    console::say("Logical operators help your code THINK SMARTER!");
    print_global_separator();

    offer_practice(
        "\n🔹 Want to practice with logical operators? (yes/no): ",
        "Logical operators",
        "Great! You learned about logical operators!",
    );
}
