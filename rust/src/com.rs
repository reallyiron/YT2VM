#[cfg(windows)]
mod imp {
    use std::mem::ManuallyDrop;
    use windows::core::{imp as raw, Interface, BSTR, GUID, HSTRING, PCWSTR, VARIANT};
    use windows::Win32::System::Com::{
        CLSIDFromProgID, CoCreateInstance, CoInitializeEx, IDispatch, CLSCTX_ALL, COINIT_APARTMENTTHREADED, DISPATCH_FLAGS, DISPATCH_METHOD, DISPATCH_PROPERTYGET,
        DISPPARAMS, EXCEPINFO,
    };
    use windows::Win32::System::Ole::{SafeArrayCreateVector, SafeArrayPutElement};
    use windows::Win32::System::Variant::VT_I4;

    const VT_DISPATCH: u16 = 9;
    const VT_UNKNOWN: u16 = 13;
    const VT_BOOL: u16 = 11;
    const VT_ARRAY: u16 = 0x2000;

    fn err_text(e: &windows::core::Error, ex: &EXCEPINFO) -> String {
        let desc = ex.bstrDescription.to_string();
        let base = format!("{} (0x{:08x})", e.message(), e.code().0 as u32);
        if desc.is_empty() {
            base
        } else {
            format!("{} - {}", desc, base)
        }
    }

    pub struct Disp(IDispatch);

    impl Disp {
        pub fn create(progid: &str) -> Result<Disp, String> {
            unsafe {
                let h = HSTRING::from(progid);
                let clsid: GUID = CLSIDFromProgID(PCWSTR(h.as_ptr())).map_err(|e| format!("{} isn't registered: {}", progid, e.message()))?;
                let d: IDispatch = CoCreateInstance(&clsid, None, CLSCTX_ALL).map_err(|e| format!("couldn't create {}: {} (0x{:08x})", progid, e.message(), e.code().0 as u32))?;
                Ok(Disp(d))
            }
        }

        fn id(&self, name: &str) -> Result<i32, String> {
            let w: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let p = PCWSTR(w.as_ptr());
            let mut id = 0i32;
            unsafe { self.0.GetIDsOfNames(&GUID::zeroed(), &p, 1, 0x0400, &mut id) }.map_err(|e| format!("{}: {}", name, e.message()))?;
            Ok(id)
        }

        fn invoke(&self, name: &str, flags: DISPATCH_FLAGS, mut args: Vec<VARIANT>) -> Result<VARIANT, String> {
            let id = self.id(name)?;
            args.reverse();
            let params = DISPPARAMS {
                rgvarg: if args.is_empty() { std::ptr::null_mut() } else { args.as_mut_ptr() },
                rgdispidNamedArgs: std::ptr::null_mut(),
                cArgs: args.len() as u32,
                cNamedArgs: 0,
            };
            let mut result = VARIANT::new();
            let mut ex: EXCEPINFO = unsafe { std::mem::zeroed() };
            let r = unsafe { self.0.Invoke(id, &GUID::zeroed(), 0x0400, flags, &params, Some(&mut result), Some(&mut ex), None) };
            let out = match r {
                Ok(()) => Ok(result),
                Err(e) => Err(format!("{}: {}", name, err_text(&e, &ex))),
            };
            unsafe {
                ManuallyDrop::drop(&mut ex.bstrSource);
                ManuallyDrop::drop(&mut ex.bstrDescription);
                ManuallyDrop::drop(&mut ex.bstrHelpFile);
            }
            out
        }

        pub fn call(&self, name: &str, args: Vec<VARIANT>) -> Result<VARIANT, String> {
            self.invoke(name, DISPATCH_METHOD, args)
        }

        pub fn get(&self, name: &str) -> Result<VARIANT, String> {
            self.invoke(name, DISPATCH_PROPERTYGET, vec![])
        }

        pub fn get_disp(&self, name: &str) -> Result<Disp, String> {
            let v = self.get(name)?;
            to_disp(&v).ok_or_else(|| format!("{} not ready", name))
        }

        pub fn get_bool(&self, name: &str) -> Option<bool> {
            let v = self.get(name).ok()?;
            let r = v.as_raw();
            unsafe {
                if r.Anonymous.Anonymous.vt == VT_BOOL {
                    Some(r.Anonymous.Anonymous.Anonymous.boolVal != 0)
                } else {
                    bool::try_from(&v).ok()
                }
            }
        }

        pub fn as_variant(&self) -> VARIANT {
            let p = self.0.clone().into_raw();
            let mut v: raw::VARIANT = unsafe { std::mem::zeroed() };
            v.Anonymous.Anonymous.vt = VT_DISPATCH;
            v.Anonymous.Anonymous.Anonymous.pdispVal = p;
            unsafe { VARIANT::from_raw(v) }
        }
    }

    fn to_disp(v: &VARIANT) -> Option<Disp> {
        let r = v.as_raw();
        unsafe {
            let vt = r.Anonymous.Anonymous.vt;
            let p = r.Anonymous.Anonymous.Anonymous.pdispVal;
            if p.is_null() {
                return None;
            }
            if vt == VT_DISPATCH {
                let d: &IDispatch = std::mem::transmute(&r.Anonymous.Anonymous.Anonymous.pdispVal);
                return Some(Disp(d.clone()));
            }
            if vt == VT_UNKNOWN {
                let u: &windows::core::IUnknown = std::mem::transmute(&r.Anonymous.Anonymous.Anonymous.punkVal);
                return u.cast::<IDispatch>().ok().map(Disp);
            }
        }
        None
    }

    fn i4_array(vals: &[u8]) -> Result<VARIANT, String> {
        unsafe {
            let psa = SafeArrayCreateVector(VT_I4, 0, vals.len() as u32);
            if psa.is_null() {
                return Err("couldn't allocate a SAFEARRAY".into());
            }
            for (i, b) in vals.iter().enumerate() {
                let idx = i as i32;
                let val = *b as i32;
                SafeArrayPutElement(psa, &idx, &val as *const i32 as *const core::ffi::c_void).map_err(|e| e.message().to_string())?;
            }
            let mut v: raw::VARIANT = std::mem::zeroed();
            v.Anonymous.Anonymous.vt = VT_ARRAY | VT_I4.0;
            v.Anonymous.Anonymous.Anonymous.parray = psa as *mut raw::SAFEARRAY;
            Ok(VARIANT::from_raw(v))
        }
    }

    pub struct ComInput {
        session: Disp,
        kb: Disp,
        mouse: Disp,
        open: bool,
    }

    impl ComInput {
        pub fn connect(vm: &str) -> Result<ComInput, String> {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            let vbox = Disp::create("VirtualBox.VirtualBox")?;
            let session = Disp::create("VirtualBox.Session")?;
            let mv = vbox.call("FindMachine", vec![VARIANT::from(BSTR::from(vm))])?;
            let machine = to_disp(&mv).ok_or("machine not found")?;
            machine.call("LockMachine", vec![session.as_variant(), VARIANT::from(1i32)])?;
            let res = (|| -> Result<(Disp, Disp), String> {
                let console = session.get_disp("Console").map_err(|_| "console not ready".to_string())?;
                let kb = console.get_disp("Keyboard").map_err(|_| "keyboard/mouse not ready".to_string())?;
                let mouse = console.get_disp("Mouse").map_err(|_| "keyboard/mouse not ready".to_string())?;
                Ok((kb, mouse))
            })();
            match res {
                Ok((kb, mouse)) => Ok(ComInput { session, kb, mouse, open: true }),
                Err(e) => {
                    let _ = session.call("UnlockMachine", vec![]);
                    Err(e)
                }
            }
        }

        pub fn close(&mut self) {
            if self.open {
                self.open = false;
                let _ = self.session.call("UnlockMachine", vec![]);
            }
        }

        pub fn put_scancodes(&mut self, codes: &[u8]) -> Result<(), String> {
            self.kb.call("PutScancodes", vec![i4_array(codes)?]).map(|_| ())
        }

        pub fn mouse_abs(&mut self, x: i64, y: i64, dz: i64, buttons: i64) -> Result<(), String> {
            self.mouse
                .call("PutMouseEventAbsolute", vec![VARIANT::from(x as i32), VARIANT::from(y as i32), VARIANT::from(dz as i32), VARIANT::from(0i32), VARIANT::from(buttons as i32)])
                .map(|_| ())
        }

        pub fn mouse_rel(&mut self, dx: i64, dy: i64, dz: i64, buttons: i64) -> Result<(), String> {
            self.mouse
                .call("PutMouseEvent", vec![VARIANT::from(dx as i32), VARIANT::from(dy as i32), VARIANT::from(dz as i32), VARIANT::from(0i32), VARIANT::from(buttons as i32)])
                .map(|_| ())
        }

        pub fn mouse_caps(&mut self) -> (Option<bool>, Option<bool>) {
            (self.mouse.get_bool("AbsoluteSupported"), self.mouse.get_bool("RelativeSupported"))
        }
    }

    impl Drop for ComInput {
        fn drop(&mut self) {
            self.close();
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub struct ComInput;

    impl ComInput {
        pub fn connect(_vm: &str) -> Result<ComInput, String> {
            Err("VirtualBox COM input is only available on Windows".into())
        }
        pub fn close(&mut self) {}
        pub fn put_scancodes(&mut self, _codes: &[u8]) -> Result<(), String> {
            Err("no COM session".into())
        }
        pub fn mouse_abs(&mut self, _x: i64, _y: i64, _dz: i64, _b: i64) -> Result<(), String> {
            Err("no COM session".into())
        }
        pub fn mouse_rel(&mut self, _x: i64, _y: i64, _dz: i64, _b: i64) -> Result<(), String> {
            Err("no COM session".into())
        }
        pub fn mouse_caps(&mut self) -> (Option<bool>, Option<bool>) {
            (None, None)
        }
    }
}

pub use imp::ComInput;
