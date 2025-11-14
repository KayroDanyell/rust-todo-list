use std::fmt;
use std::fmt::Debug;

struct Task {
    code : i16 ,
    name: String,
}
impl Task {
    
}
impl Debug for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Task")
            .field("code", &self.code)
            .field("name", &self.name)
            .finish()
    }
}