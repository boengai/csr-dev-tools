//! The document the TypeScript editor opens with: `main`'s `SAMPLE_CODE`.

pub(crate) const SAMPLE_CODE: &str = "type User = {
  name: string
  age: number
  email: string
}

const greet = (user: User): string => {
  return `Hello, ${user.name}! You are ${user.age} years old.`
}

const users: Array<User> = [
  { name: 'Alice', age: 30, email: 'alice@example.com' },
  { name: 'Bob', age: 25, email: 'bob@example.com' },
]

const messages = users.map(greet)
console.log(messages)
";
