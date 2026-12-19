# Motion Lab 0.1 | Windows x64

Extract the entire ZIP into a writable folder and run motion.exe. The demo needs no Python, sensors or internet. The executable is unsigned. Use a 1280 × 800 window or larger. Rebuild with stable Rust using cargo build --release --locked and run tests with cargo test --release --locked. Configuration and recordings are read beside the executable, including when built in target/release.

![Two views of the demo](preview.png)

## First session

1. Watch the demo and select 1:1 mode to toggle the example constraints. Orange joint centers mark visible rotation differences. Both characters share the same dimensions. The direct comparison preserves rotations by design.
2. Select Full body to cycle between left hand, right hand and full body. Orbit with right drag, zoom with the wheel, reset with Home. Space pauses the display. The camera follows the pelvis or selected hand.
3. Press 1 through 4 to teach a pose class. Add several examples per class. Delete clears the session memory. The nearest example wins when the tracked joint set matches and root-mean-square angular error is at most 12 degrees. Up to 256 examples are held in memory. Scores can be diluted by many stationary joints. This is a simple classifier, independent of the motion path.
4. Press R to record, then R again before closing. Replay loads the most recently modified .motion file in the application folder. Move other takes elsewhere to select an older one. The .csv file contains one row per joint per recorded frame. Live recording samples the most recent packet at display rate, skips duplicate times and stops at 18,000 frames. A sender should keep timestamps increasing. Stop and start a fresh take after a clock reset. Pauses leave timestamp gaps. Replay holds each sample until the next timestamp.
5. To test live input, choose Live UDP and run python bridge.py --demo in this folder with Python 3.10 or later. This exercises four sensors and leaves other joints untracked. Ctrl+C stops the sender. The last pose freezes after 250 ms without updates. The receiver accepts a fresh timestamp epoch after 500 ms of silence. Run one instance and one sender.

## Mid-budget sensor plan

Start by verifying access to timestamped orientation data before purchasing any tracker. Use one common sensor clock or resample all sources to a common time in the adapter. Start with a chest reference and one upper arm, forearm and hand. Add the second arm, pelvis and head for nine segments. Add two thighs, two shins and two feet for 15. Use gloves or optical hand tracking for the remaining 30 finger segments. Test the hand path early if manipulation is the priority. One wrist tracker cannot measure finger articulation.

For each device, convert its axes and handedness into the common frame. For IMUs, use orientation estimates from the device or vendor fusion software. With all trackers present, stand facing +Z with arms down, fingers extended and legs straight. Press C once in Live mode to make this the neutral pose and zero translation. Backspace resets calibration. Reselecting a source also resets it. Recalibrate after remounting. Calibration removes a fixed mounting offset, without compensating for time-varying drift. Without external position tracking, leave root translation at zero. The viewer does not estimate displacement from accelerometers.

Copy lengths.example.csv to lengths.csv and edit the distances in metres from parent joint to named joint. For example left_elbow measures shoulder to elbow. The entire profile falls back to defaults for malformed entries. Custom lengths affect both characters. Pelvis height remains 0.93 m at zero translation, so adjust root Y for different legs. The mesh is illustrative and has no collision detection, foot locking, force, balance or contact model.

## Adapter contract

Supply newline-delimited JSON to bridge.py on stdin in real time. Each line is a complete snapshot. The bridge sends one UTF-8 UDP datagram to 127.0.0.1 port 49160. It accepts fused world quaternions in xyzw arrays, tagged wxyz arrays, and pairs of optical markers on segments pointing downward at rest. Two markers give direction only, leaving axial twist unresolved. The upward singularity uses a fixed half-turn. Use full orientations for wrists and fingers. No raw EMG, Bluetooth or vendor SDK drivers are included.

    {"ms":100,"root":[0,0,0],"segments":{"pelvis":[0,0,0,1],"chest":{"wxyz":[1,0,0,0]},"left_shoulder":{"markers":[[0,0,0],[0,-1,0]]}}}

Native format for the same snapshot, also used in .motion files

    100,0,0,0,pelvis:0:0:0:1,chest:0:0:0:1,left_shoulder:0:0:0:1

Use unsigned integer milliseconds, XYZ displacement in metres, then unique joint names and unit world rotations in xyzw order. Stay below 8192 bytes per frame. Right-handed coordinates use +Y up, +Z forward and +X toward the subject's left. Missing joints inherit parent orientation with identity local rotation. A tracked segment below a missing ancestor can absorb the missing rotation. Gray indicates untracked data. A recording saves calibrated world orientations. Never assume untracked entries in an export were measured.

| Name | Segment being measured |
| --- | --- |
| pelvis, chest, head | Pelvis, trunk and head |
| left_shoulder, left_elbow, left_wrist | Upper arm, forearm, hand |
| left_hip, left_knee, left_ankle | Thigh, shin, foot |
| left_index_1, left_index_2, left_index_3 | Proximal through distal finger segments |

Replace left with right for the opposite side. Digit names are thumb, index, middle, ring and little. Each has three segments. Reference offsets and hierarchy are defined in src/rig.rs.

## Robotics handoff

The CSV reports timestamp, segment name, tracking flag, world joint position in metres and parent-relative quaternion after the selected limit policy. The pelvis rotation is world-relative. Translation includes the nominal hip height. The demo limits constrain rotation magnitude around neutral, without modeling actual robot axes or torque. Use these files for offline kinematics research only. A physical implementation needs a robot-specific model, inverse kinematics, timing and independent safety controls. No motor or medical device output exists here.

Validate actual tracking against a separate reference. Measure orientation error, fingertip distance, end-to-end delay, packet loss and drift during holds and repeated movements. The synthetic tests cover software behavior only. Keep personal motion files private. No cloud transmission is built into the application.
