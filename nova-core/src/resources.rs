use std::{any::{Any, TypeId, type_name}, collections::HashMap};

pub struct Resources {
    resources: HashMap<TypeId, Box<dyn Any>>,
}

impl Resources {
    pub(crate) fn new() -> Self {
        Self {
            resources: HashMap::new()
        }
    }

    pub fn insert<T: Any>(&mut self, resource: T) {
        let old_value = self.resources.insert(TypeId::of::<T>(), Box::new(resource));
        if old_value.is_some() {
            panic!("Resource of type {} is already inserted", type_name::<T>());
        }
    }

    pub fn get<T: Any>(&self) -> Option<&T> {
        self.resources.get(&TypeId::of::<T>())
        .and_then(|any_value| any_value.downcast_ref())
    }

    pub fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.resources.get_mut(&TypeId::of::<T>())
        .and_then(|any_value| any_value.downcast_mut())
    }
}