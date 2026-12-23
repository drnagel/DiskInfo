//! Safe(ish) helpers around the I/O Registry.

use std::os::raw::c_char;

use core_foundation::base::{CFType, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_foundation_sys::base::kCFAllocatorDefault;
use core_foundation_sys::dictionary::{CFDictionaryRef, CFMutableDictionaryRef};

use super::ffi::*;

/// Owned I/O Kit object reference, released on drop.
pub struct IoObject(io_object_t);

impl IoObject {
    /// Takes ownership of `raw`; returns `None` for `IO_OBJECT_NULL`.
    pub fn from_raw(raw: io_object_t) -> Option<Self> {
        (raw != IO_OBJECT_NULL).then_some(IoObject(raw))
    }

    pub fn raw(&self) -> io_object_t {
        self.0
    }

    pub fn conforms_to(&self, class: &[u8]) -> bool {
        debug_assert_eq!(class.last(), Some(&0));
        unsafe { IOObjectConformsTo(self.0, class.as_ptr() as *const c_char) != 0 }
    }

    /// Reads a property, or `None` if it does not exist.
    pub fn property(&self, key: &str) -> Option<CFType> {
        let key = CFString::new(key);
        let raw = unsafe {
            IORegistryEntryCreateCFProperty(
                self.0,
                key.as_concrete_TypeRef(),
                kCFAllocatorDefault,
                0,
            )
        };
        if raw.is_null() {
            None
        } else {
            Some(unsafe { CFType::wrap_under_create_rule(raw) })
        }
    }

    pub fn has_property(&self, key: &str) -> bool {
        self.property(key).is_some()
    }

    pub fn string_property(&self, key: &str) -> Option<String> {
        self.property(key).and_then(|v| cf_to_string(&v))
    }

    pub fn u64_property(&self, key: &str) -> Option<u64> {
        self.property(key).and_then(|v| cf_to_u64(&v))
    }

    pub fn bool_property(&self, key: &str) -> Option<bool> {
        self.property(key).and_then(|v| cf_to_bool(&v))
    }

    pub fn dict_property(&self, key: &str) -> Option<Dict> {
        self.property(key).and_then(Dict::from_cf)
    }

    pub fn parent(&self) -> Option<IoObject> {
        let mut parent: io_registry_entry_t = IO_OBJECT_NULL;
        let kr = unsafe {
            IORegistryEntryGetParentEntry(
                self.0,
                kIOServicePlane.as_ptr() as *const c_char,
                &mut parent,
            )
        };
        if kr == KERN_SUCCESS {
            IoObject::from_raw(parent)
        } else {
            None
        }
    }

    pub fn children(&self) -> Vec<IoObject> {
        let mut iter: io_iterator_t = IO_OBJECT_NULL;
        let kr = unsafe {
            IORegistryEntryGetChildIterator(
                self.0,
                kIOServicePlane.as_ptr() as *const c_char,
                &mut iter,
            )
        };
        if kr != KERN_SUCCESS {
            return Vec::new();
        }
        let iter = IoObject(iter);
        iterate(&iter)
    }

    /// Depth-first search of the service-plane subtree for the first entry matching `pred`.
    pub fn find_descendant(
        &self,
        pred: &dyn Fn(&IoObject) -> bool,
        depth: usize,
    ) -> Option<IoObject> {
        if depth == 0 {
            return None;
        }
        for child in self.children() {
            if pred(&child) {
                return Some(child);
            }
            if let Some(found) = child.find_descendant(pred, depth - 1) {
                return Some(found);
            }
        }
        None
    }

    /// Returns this entry or the closest ancestor that has `key`.
    pub fn self_or_ancestor_with(&self, key: &str, max_levels: usize) -> Option<IoObject> {
        if self.has_property(key) {
            return Some(self.clone_ref());
        }
        let mut current = self.parent()?;
        for _ in 0..max_levels {
            if current.has_property(key) {
                return Some(current);
            }
            current = current.parent()?;
        }
        None
    }

    /// Returns this entry or the closest ancestor of an I/O Kit class.
    pub fn self_or_ancestor_of_class(&self, class: &[u8], max_levels: usize) -> Option<IoObject> {
        let mut current = self.clone_ref();
        for _ in 0..max_levels {
            if current.conforms_to(class) {
                return Some(current);
            }
            current = current.parent()?;
        }
        None
    }

    fn clone_ref(&self) -> IoObject {
        // An extra parent/child round trip is not needed: retain via IOObjectRetain.
        extern "C" {
            fn IOObjectRetain(object: io_object_t) -> kern_return_t;
        }
        unsafe { IOObjectRetain(self.0) };
        IoObject(self.0)
    }
}

impl Drop for IoObject {
    fn drop(&mut self) {
        unsafe { IOObjectRelease(self.0) };
    }
}

/// Collects all objects from an iterator.
pub fn iterate(iter: &IoObject) -> Vec<IoObject> {
    let mut out = Vec::new();
    loop {
        let next = unsafe { IOIteratorNext(iter.raw()) };
        match IoObject::from_raw(next) {
            Some(obj) => out.push(obj),
            None => break,
        }
    }
    out
}

/// All registered services of an I/O Kit class (e.g. `IOBlockStorageDevice`).
pub fn services_of_class(class: &[u8]) -> Result<Vec<IoObject>, String> {
    debug_assert_eq!(class.last(), Some(&0));
    matching_services(unsafe { IOServiceMatching(class.as_ptr() as *const c_char) })
}

/// The service with this registry entry ID, if it still exists.
pub fn service_with_id(entry_id: u64) -> Option<IoObject> {
    matching_services(unsafe { IORegistryEntryIDMatching(entry_id) })
        .ok()?
        .into_iter()
        .next()
}

/// Runs a matching dictionary, which is consumed.
fn matching_services(matching: CFMutableDictionaryRef) -> Result<Vec<IoObject>, String> {
    if matching.is_null() {
        return Err("I/O Kit returned no matching dictionary".into());
    }
    let mut iter: io_iterator_t = IO_OBJECT_NULL;
    // IOServiceGetMatchingServices consumes the matching dictionary.
    let kr = unsafe {
        IOServiceGetMatchingServices(kIOMainPortDefault, matching as CFDictionaryRef, &mut iter)
    };
    if kr != KERN_SUCCESS {
        return Err(format!(
            "IOServiceGetMatchingServices failed: {}",
            kr_hex(kr)
        ));
    }
    match IoObject::from_raw(iter) {
        Some(iter) => Ok(iterate(&iter)),
        None => Ok(Vec::new()),
    }
}

/// A CFDictionary with string keys, read-only.
pub struct Dict(CFDictionary<CFString, CFType>);

impl Dict {
    fn from_cf(v: CFType) -> Option<Dict> {
        use core_foundation_sys::dictionary::CFDictionaryGetTypeID;
        if v.type_of() != unsafe { CFDictionaryGetTypeID() } {
            return None;
        }
        let dict = unsafe {
            CFDictionary::<CFString, CFType>::wrap_under_get_rule(
                v.as_CFTypeRef() as CFDictionaryRef
            )
        };
        Some(Dict(dict))
    }

    pub fn get(&self, key: &str) -> Option<CFType> {
        let key = CFString::new(key);
        self.0.find(&key).map(|v| v.clone())
    }

    pub fn string(&self, key: &str) -> Option<String> {
        self.get(key).and_then(|v| cf_to_string(&v))
    }
}

pub fn cf_to_string(v: &CFType) -> Option<String> {
    v.downcast::<CFString>()
        .map(|s| s.to_string().trim().to_string())
}

pub fn cf_to_u64(v: &CFType) -> Option<u64> {
    v.downcast::<CFNumber>()
        .and_then(|n| n.to_i64())
        .and_then(|n| u64::try_from(n).ok())
}

pub fn cf_to_bool(v: &CFType) -> Option<bool> {
    v.downcast::<CFBoolean>().map(bool::from)
}

/// Formats a kernel / IOReturn code as the familiar `0xE00002C1` hex form.
pub fn kr_hex(kr: kern_return_t) -> String {
    format!("0x{:08X}", kr as u32)
}
