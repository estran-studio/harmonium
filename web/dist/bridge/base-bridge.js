/**
 * Abstract base class providing shared functionality for Harmonium bridges.
 * Subclasses must implement communication-specific methods.
 */
export class BaseBridge {
    currentState;
    subscribers = new Set();
    constructor(initialState) {
        this.currentState = initialState;
    }
    /**
     * Update the current state and notify all subscribers.
     */
    updateState(updates) {
        this.currentState = { ...this.currentState, ...updates };
        this.notifySubscribers();
    }
    /**
     * Notify all subscribers of state changes.
     */
    notifySubscribers() {
        this.subscribers.forEach((cb) => cb(this.currentState));
    }
    // === Mode Control ===
    useEmotionMode() {
        this.sendCommand('use_emotion_mode');
        this.updateState({ isEmotionMode: true });
    }
    useDirectMode() {
        this.sendCommand('use_direct_mode');
        this.updateState({ isEmotionMode: false });
    }
    // === Emotional Controls ===
    setArousal(value) {
        this.sendCommand('set_arousal', value);
        this.updateState({ arousal: value });
    }
    setValence(value) {
        this.sendCommand('set_valence', value);
        this.updateState({ valence: value });
    }
    setDensity(value) {
        this.sendCommand('set_density', value);
        this.updateState({ density: value });
    }
    setTension(value) {
        this.sendCommand('set_tension', value);
        this.updateState({ tension: value });
    }
    // === Algorithm & Harmony Mode ===
    setAlgorithm(mode) {
        this.sendCommand('set_algorithm', mode);
    }
    setHarmonyMode(mode) {
        this.sendCommand('set_harmony_mode', mode);
    }
    setPolySteps(steps) {
        this.sendCommand('set_poly_steps', steps);
    }
    // === Direct Controls ===
    setDirectBpm(value) {
        this.sendCommand('set_direct_bpm', value);
    }
    setDirectEnableRhythm(enabled) {
        this.sendCommand('set_direct_enable_rhythm', enabled);
    }
    setDirectEnableHarmony(enabled) {
        this.sendCommand('set_direct_enable_harmony', enabled);
    }
    setDirectEnableMelody(enabled) {
        this.sendCommand('set_direct_enable_melody', enabled);
    }
    setDirectEnableVoicing(enabled) {
        this.sendCommand('set_direct_enable_voicing', enabled);
    }
    setDirectFixedKick(enabled) {
        this.sendCommand('set_direct_fixed_kick', enabled);
    }
    setDirectRhythmMode(mode) {
        this.sendCommand('set_direct_rhythm_mode', mode);
    }
    setDirectRhythmSteps(steps) {
        this.sendCommand('set_direct_rhythm_steps', steps);
    }
    setDirectRhythmPulses(pulses) {
        this.sendCommand('set_direct_rhythm_pulses', pulses);
    }
    setDirectRhythmRotation(rotation) {
        this.sendCommand('set_direct_rhythm_rotation', rotation);
    }
    setDirectRhythmDensity(density) {
        this.sendCommand('set_direct_rhythm_density', density);
    }
    setDirectRhythmTension(tension) {
        this.sendCommand('set_direct_rhythm_tension', tension);
    }
    setDirectSecondarySteps(steps) {
        this.sendCommand('set_direct_secondary_steps', steps);
    }
    setDirectSecondaryPulses(pulses) {
        this.sendCommand('set_direct_secondary_pulses', pulses);
    }
    setDirectSecondaryRotation(rotation) {
        this.sendCommand('set_direct_secondary_rotation', rotation);
    }
    // Set all rhythm parameters at once (avoids read-modify-write race)
    setAllRhythmParams(mode, steps, pulses, rotation, density, tension, secondarySteps, secondaryPulses, secondaryRotation) {
        this.sendCommand('set_all_rhythm_params', mode, steps, pulses, rotation, density, tension, secondarySteps, secondaryPulses, secondaryRotation);
    }
    setDirectHarmonyTension(tension) {
        this.sendCommand('set_direct_harmony_tension', tension);
    }
    setDirectHarmonyValence(valence) {
        this.sendCommand('set_direct_harmony_valence', valence);
    }
    setDirectMelodySmoothness(smoothness) {
        this.sendCommand('set_direct_melody_smoothness', smoothness);
    }
    setDirectVoicingDensity(density) {
        this.sendCommand('set_direct_voicing_density', density);
    }
    setDirectVoicingTension(tension) {
        this.sendCommand('set_direct_voicing_tension', tension);
    }
    // === Channel Controls ===
    setChannelMuted(channel, muted) {
        this.sendCommand('set_channel_muted', channel, muted);
        this.currentState.channelMuted[channel] = muted;
    }
    setChannelRouting(channel, routing) {
        this.sendCommand('set_channel_routing', channel, routing);
    }
    setChannelGain(channel, gain) {
        this.currentState.channelGains[channel] = gain;
        this.sendCommand('set_channel_gain', channel, gain);
    }
    // === State Subscription ===
    subscribe(callback) {
        this.subscribers.add(callback);
        // Immediately call with current state
        callback(this.currentState);
        return () => {
            this.subscribers.delete(callback);
        };
    }
    getState() {
        return { ...this.currentState };
    }
}
