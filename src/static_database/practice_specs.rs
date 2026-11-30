//! Practice task specifications, ported from `static_database/practice_specs.py`.

pub enum OutputSpec {
    AnyStdout,
    FunctionReturn {
        name: &'static str,
        inputs: &'static [&'static str],
    },
}

pub struct PracticeSpec {
    pub instructions: &'static str,
    pub example: &'static str,
    pub hints: &'static [&'static str],
    pub output: OutputSpec,
}

pub static PRACTICE_SPECS: &[(&str, PracticeSpec)] = &[
    (
        "Hello World",
        PracticeSpec {
            instructions: "Write a Python program that prints 'Hello, World!'",
            example: "print('Hello, World!')",
            hints: &["use print()", "put the text inside quotes"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Functions",
        PracticeSpec {
            instructions: "Create a function called 'greet' that takes a 'name' parameter and returns a greeting message. Then call it with your name!",
            example: r#"def greet(name):
    return f'Hello, {name}!'

print(greet('YourName'))"#,
            hints: &["define the function with def", "use return", "call the function"],
            output: OutputSpec::FunctionReturn {
                name: "greet",
                inputs: &["Ali"],
            },
        },
    ),
    (
        "Variables",
        PracticeSpec {
            instructions: "Create three variables: 'name' (your name as string), 'age' (your age as number), and 'hobby' (your hobby as string). Then print all of them!",
            example: r#"name = 'John'
age = 20
hobby = 'Coding'
print(f'Name: {name}, Age: {age}, Hobby: {hobby}')"#,
            hints: &["use = to assign", "use print()"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Relational operators",
        PracticeSpec {
            instructions: "Create two number variables (a and b) and use at least 2 different relational operators (==, !=, >, <, >=, <=) to compare them. Print each comparison result!",
            example: r#"a = 10
b = 5
print(f'a > b: {a > b}')
print(f'a == b: {a == b}')
print(f'a >= b: {a >= b}')"#,
            hints: &["assign two numbers", "compare them", "print the results"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Assignment operators",
        PracticeSpec {
            instructions: "Create a variable x with an initial value. Then use at least 2 compound assignment operators (+=, -=, *=, /=, etc.) and print x after each operation!",
            example: r#"x = 10
print(f'Initial x: {x}')
x += 5
print(f'After x += 5: {x}')
x *= 2
print(f'After x *= 2: {x}')"#,
            hints: &["start with a value", "use += or *=, then print"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Logical operators",
        PracticeSpec {
            instructions: "Create two boolean variables (e.g., is_raining, has_umbrella). Use logical operators (and/or/not) to make decisions and print the results!",
            example: r#"is_raining = True
has_umbrella = False
print(f'Should I go out? {not is_raining or has_umbrella}')"#,
            hints: &["assign True/False", "combine with and/or/not", "print"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Type conversion",
        PracticeSpec {
            instructions: "Create a string variable 'num_str' with a number value. Convert it to int and float. Print the type before and after each conversion!",
            example: r#"num_str = '42'
print(f'Original type: {type(num_str)}')
num_int = int(num_str)
print(f'After int(): {num_int}, Type: {type(num_int)}')
num_float = float(num_str)
print(f'After float(): {num_float}, Type: {type(num_float)}')"#,
            hints: &["use int() and float()", "print type() to check"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Input function",
        PracticeSpec {
            instructions: "Write a program that asks for a user's name and age using input(). Then print a message using both values!",
            example: r#"name = input('Enter your name: ')
age = input('Enter your age: ')
print(f'Hello {name}, you are {age} years old!')"#,
            hints: &["use input()", "store the result", "print a message"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Comments in Python",
        PracticeSpec {
            instructions: "Write a small Python program with at least 3 lines of code. Add comments explaining what each part does! Use both single-line (#) and inline comments.",
            example: r#"# This program greets the user
name = 'Student'  # Store the name
# Print the greeting
print(f'Hello, {name}!')"#,
            hints: &["start a comment with #", "put code and comments together", "print something"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Strings in Python",
        PracticeSpec {
            instructions: "Create a string variable with your name. Use at least 3 string operations (e.g., upper(), lower(), concatenation with +, indexing with [], or slicing). Print each result!",
            example: r#"name = 'Python Learner'
print(f'Original: {name}')
print(f'Uppercase: {name.upper()}')
print(f'First letter: {name[0]}')
print(f'First 6 chars: {name[:6]}')
print(f'Reversed: {name[::-1]}')"#,
            hints: &["assign a string", "try .upper() or slicing", "print each result"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Data types in Python",
        PracticeSpec {
            instructions: "Create at least 4 variables of different data types (int, float, str, bool). Use type() to check and print each variable's type!",
            example: r#"age = 25
score = 95.5
name = 'Student'
is_active = True
print(f'age type: {type(age)}')
print(f'score type: {type(score)}')
print(f'name type: {type(name)}')
print(f'is_active type: {type(is_active)}')"#,
            hints: &["assign int, float, str, bool", "print type() of each"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Conditional statements",
        PracticeSpec {
            instructions: "Write a program that checks if a number is positive, negative, or zero. Use if-elif-else statements and print the result!",
            example: r#"num = 10
if num > 0:
    print('Positive number')
elif num < 0:
    print('Negative number')
else:
    print('Zero')"#,
            hints: &["use if / elif / else", "indent the blocks", "print the result"],
            output: OutputSpec::AnyStdout,
        },
    ),
    (
        "Lists in Python",
        PracticeSpec {
            instructions: "Create a list of your favorite colors. Add a new color using append(), remove one color, and sort the list. Print the list after each operation!",
            example: r#"colors = ['red', 'blue', 'green']
print(f'Original: {colors}')
colors.append('yellow')
print(f'After append: {colors}')
colors.remove('blue')
print(f'After remove: {colors}')
colors.sort()
print(f'After sort: {colors}')"#,
            hints: &["create a list with []", "use .append() and .remove()", "print the list"],
            output: OutputSpec::AnyStdout,
        },
    ),
];

pub fn find(topic: &str) -> Option<&'static PracticeSpec> {
    PRACTICE_SPECS
        .iter()
        .find(|(name, _)| *name == topic)
        .map(|(_, spec)| spec)
}
