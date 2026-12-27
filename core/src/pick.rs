//! Chooses audio devices for slots the user has not set.

use crate::audio::DeviceInfo;
use crate::config::Devices;

/// Name of VB-Cable's playback side, the device the virtual mic plays into. The driver also
/// adds a "CABLE In 16ch" output, which is not the one Discord users expect.
pub fn cable_input(outputs: &[DeviceInfo]) -> Option<String> {
    outputs.iter().find(|d| d.name.starts_with("CABLE Input")).map(|d| d.name.clone())
}

/// Virtual devices would feed the cable back into itself; Stereo Mix would send everything
/// the PC plays into the call.
fn is_real(name: &str) -> bool {
    !name.contains("VB-Audio") && !name.starts_with("CABLE ") && !name.starts_with("Stereo Mix")
}

/// The Windows default if it is real hardware, else the first device that is. Installing
/// VB-Cable can make the cable itself the default.
fn real_device(devices: &[DeviceInfo]) -> Option<String> {
    let mut real = devices.iter().filter(|d| is_real(&d.name));
    let first = real.clone().next();
    real.find(|d| d.is_default).or(first).map(|d| d.name.clone())
}

/// Fills the empty slots and leaves the rest alone. Does nothing once the user has set a slot
/// to None by hand. Returns whether anything changed.
pub fn fill_empty(devices: &mut Devices, outputs: &[DeviceInfo], inputs: &[DeviceInfo]) -> bool {
    if !devices.auto {
        return false;
    }
    let before = devices.clone();
    // A setup that already has a virtual mic but no microphone was made that way on purpose.
    if devices.microphone.is_none() && devices.virtual_mic.is_none() {
        devices.microphone = real_device(inputs);
    }
    if devices.speakers.is_none() {
        devices.speakers = real_device(outputs);
    }
    if devices.virtual_mic.is_none() {
        devices.virtual_mic = cable_input(outputs);
    }
    *devices != before
}

#[cfg(test)]
mod tests {
    use super::*;

    const CABLE: &str = "CABLE Input (VB-Audio Virtual Cable)";

    /// The first name is the Windows default.
    fn list(names: &[&str]) -> Vec<DeviceInfo> {
        names.iter().enumerate().map(|(i, n)| DeviceInfo { name: n.to_string(), is_default: i == 0 }).collect()
    }

    #[test]
    fn fills_every_slot_and_skips_a_cable_that_became_the_default() {
        let mut d = Devices::default();
        let outputs = list(&[CABLE, "CABLE In 16ch (VB-Audio Virtual Cable)", "Speakers (Realtek)"]);
        let inputs = list(&["CABLE Output (VB-Audio Virtual Cable)", "Stereo Mix (Realtek)", "Headset Mic"]);
        assert!(fill_empty(&mut d, &outputs, &inputs));
        assert_eq!(d.speakers.as_deref(), Some("Speakers (Realtek)"));
        assert_eq!(d.microphone.as_deref(), Some("Headset Mic"));
        assert_eq!(d.virtual_mic.as_deref(), Some(CABLE));
        assert!(!fill_empty(&mut d, &outputs, &inputs), "nothing left to fill");
    }

    #[test]
    fn prefers_the_windows_default() {
        let mut outputs = list(&["Monitor", "Headphones"]);
        outputs[0].is_default = false;
        outputs[1].is_default = true;
        let mut d = Devices::default();
        fill_empty(&mut d, &outputs, &[]);
        assert_eq!(d.speakers.as_deref(), Some("Headphones"));
        assert_eq!(d.virtual_mic, None);
    }

    #[test]
    fn keeps_what_the_user_chose() {
        let mut d = Devices { speakers: Some("Unplugged DAC".into()), virtual_mic: Some("Voicemeeter".into()), ..Devices::default() };
        assert!(!fill_empty(&mut d, &list(&["Speakers", CABLE]), &list(&["Headset Mic"])));
        assert_eq!(d.microphone, None);

        let mut off = Devices { auto: false, ..Devices::default() };
        assert!(!fill_empty(&mut off, &list(&["Speakers", CABLE]), &list(&["Headset Mic"])));
    }
}
