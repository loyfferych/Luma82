# AK820 compatibility and validation

The tested unit is a wired AJAZZ AK820 with red switches and a white backlight. A model name alone does not establish protocol compatibility.

| Check | Value on the tested unit |
| --- | --- |
| USB vendor / product | `1A2C:9605` |
| USB bcdDevice | `0116` |
| Product / manufacturer | `USB Gaming Keyboard` / `SEMICO` |
| Usage page / usage | `FF01:0001` |
| Output and Feature reports | 8 bytes each, report ID `07` |
| Feature response observed | `07 01 16 00 00 00 00 00` |

The Windows bridge checks the manufacturer prefix, product name and HID descriptors. The Rust worker checks the first three response bytes. No matching collection, multiple matches or an unexpected response prevent writes. The USB version field does not identify a PCB revision, switch type or LED color.

## Signal path

Windows playback → WASAPI loopback → 2,048-sample Hann window → FFT and 16 bands → beat detector → envelope → HID worker.

The input window spans 42.7 ms at 48 kHz. The nominal output interval is 36 ms. Only one brightness update can wait for the HID worker. Small changes and duplicate values can be skipped. These figures describe software timing. Optical latency has not been measured.

The two music commands select a controller pattern and an intensity in the range 0–255. An individual key mask is unavailable for this model through the tested interface. The music keyboard preview uses the same aggregate level for all keys. The onboard effect previews in Lighting are illustrations.

## Validation scope

| Check | Result |
| --- | --- |
| Offline tests | 28 passed. The manual hardware test and documentation renderer are separate. |
| 1.1.0 physical audio test | 18 seconds at 48 kHz, synthetic 120 BPM rhythm, 36 detected attacks, 464 successful Windows transfers across six modes |
| Earlier pattern comparison | The operator observed visible pulses and two different patterns on this unit |
| Rewriting assignments or resetting memory | Deliberately excluded from physical testing |
| Other AK820 revisions and PCB markings | Unverified |

Successful HID calls confirm that Windows accepted the transfer. They do not measure light output. The new presets have not been compared visually on multiple boards. The appearance of actual LEDs depends on the controller. No hardware writes are required to build the app or regenerate its screenshots.

## Reporting an unsupported keyboard

Use the hardware issue template. Include the model variant, VID, PID, REV and visible error code. Remove serial numbers and device paths. Do not send profile exports or bypass the device checks.
