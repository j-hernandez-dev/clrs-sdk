//! Las clases de valor que puede tener algo, y las que da cada operación.

use std::ops::{BitOr, BitOrAssign};

use catalog::memory::Type;
use catalog::values::Kind as Value;

/// Un conjunto de clases de valor.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Kinds(u8);

impl Kinds {
    pub const NUMBER: Self = Self::of(Value::Number);
    pub const TEXT: Self = Self::of(Value::Text);
    pub const BOOLEAN: Self = Self::of(Value::Boolean);
    pub const NULL: Self = Self::of(Value::Null);
    pub const ARRAY: Self = Self::of(Value::Array);
    pub const FUNCTION: Self = Self::of(Value::Function);
    pub const POINTER: Self = Self::of(Value::Pointer);
    /// Puede ser cualquier cosa.
    pub const UNKNOWN: Self = Self(128);

    const fn of(kind: Value) -> Self {
        Self(match kind {
            Value::Number => 1,
            Value::Text => 2,
            Value::Boolean => 4,
            Value::Null => 8,
            Value::Array => 16,
            Value::Function => 32,
            Value::Pointer => 64,
        })
    }

    /// Las de lo que devuelve una función de biblioteca. Ninguna, si depende de lo que recibe.
    pub fn of_all(kinds: &[Value]) -> Self {
        if kinds.is_empty() {
            Self::UNKNOWN
        } else {
            kinds
                .iter()
                .fold(Self::default(), |all, &kind| all | Self::of(kind))
        }
    }

    pub const fn of_type(kind: Type) -> Self {
        match kind {
            Type::Boolean => Self::BOOLEAN,
            Type::Character => Self::TEXT,
            Type::Pointer => Self(Self::POINTER.0 | Self::NULL.0),
            _ => Self::NUMBER,
        }
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn has(self, others: Self) -> bool {
        self.0 & others.0 != 0
    }

    pub const fn within(self, others: Self) -> Self {
        Self(self.0 & others.0)
    }

    pub const fn without(self, others: Self) -> Self {
        Self(self.0 & !others.0)
    }

    /// Las que tiene, en el orden en que se dicen. Ninguna, si puede ser cualquiera.
    pub fn list(self) -> Vec<Value> {
        if self.has(Self::UNKNOWN) {
            return Vec::new();
        }

        [
            Value::Number,
            Value::Text,
            Value::Boolean,
            Value::Array,
            Value::Function,
            Value::Pointer,
            Value::Null,
        ]
        .into_iter()
        .filter(|&kind| self.has(Self::of(kind)))
        .collect()
    }

    /// Lo que da `a + b`: suma números, avanza un puntero o une textos.
    pub fn plus(self, other: Self) -> Self {
        if self.is_empty() || other.is_empty() {
            return Self::default();
        }

        let (left, right) = (self.as_operand(), other.as_operand());
        let joins = Self::TEXT | Self::ARRAY | Self::FUNCTION;
        let may_join = |one: Self, other: Self| {
            one.has(joins) || (one.has(Self::UNKNOWN) && !other.has(Self::POINTER))
        };
        let mut result = Self::default();

        if left.has(Self::POINTER) || right.has(Self::POINTER) {
            result |= Self::POINTER;
        }
        if may_join(left, right) || may_join(right, left) {
            result |= Self::TEXT;
        }
        if left.has(Self::ADDS) && right.has(Self::ADDS) {
            result |= Self::NUMBER;
        }
        result
    }

    /// Lo que da `a - b`: resta números, retrocede un puntero o mide lo que hay entre dos.
    pub fn minus(self, other: Self) -> Self {
        if self.is_empty() || other.is_empty() {
            return Self::default();
        }

        let (left, right) = (self.as_operand(), other.as_operand());
        let mut result = Self::default();

        if left.has(Self::POINTER) && right.has(Self::ADDS) {
            result |= Self::POINTER;
        }
        if left != Self::POINTER || right.has(Self::POINTER) {
            result |= Self::NUMBER;
        }
        result
    }

    /// Lo que cuenta como un número.
    const ADDS: Self = Self(Self::NUMBER.0 | Self::BOOLEAN.0 | Self::NULL.0 | Self::UNKNOWN.0);

    /// Un puntero que se suma o se resta no es NULO: sería un error.
    const fn as_operand(self) -> Self {
        if self.has(Self::POINTER) {
            self.without(Self::NULL)
        } else {
            self
        }
    }
}

impl BitOr for Kinds {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl BitOrAssign for Kinds {
    fn bitor_assign(&mut self, other: Self) {
        self.0 |= other.0;
    }
}
