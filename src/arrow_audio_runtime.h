#ifndef ARROW_AUDIO_RUNTIME_H
#define ARROW_AUDIO_RUNTIME_H
#include <stdint.h>
#include <math.h>

/* Final Unified Audio-Visual Physics Coupling & Multi-Voice Spatial Mixer */
#ifndef ARROW_AV_MULTISENSORY_ENGINE
#define ARROW_AV_MULTISENSORY_ENGINE 1

/* Coupled Speed-of-Light vs Speed-of-Sound Arrival Delay (Thunder/Explosion Realism) */
static inline float arrow_av_thunder_delay_seconds(float distance_meters) {
    if (distance_meters <= 0.0f) return 0.0f;
    const float inv_sound = 1.0f / 343.0f;
    const float inv_light = 1.0f / 299792458.0f;
    return distance_meters * (inv_sound - inv_light);
}

/* Unified Material Acoustic-Optical Impedance (0=Air, 1=Water, 2=Wood, 3=Metal/Glass) */
static inline void arrow_av_material_coupling(
    int32_t material_id, float* out_acoustic_reflect, float* out_optical_f0
) {
    if (!out_acoustic_reflect || !out_optical_f0) return;
    switch (material_id) {
        case 1: *out_acoustic_reflect = 0.99f; *out_optical_f0 = 0.02f; break; /* Water */
        case 2: *out_acoustic_reflect = 0.68f; *out_optical_f0 = 0.04f; break; /* Wood */
        case 3: *out_acoustic_reflect = 0.96f; *out_optical_f0 = 0.85f; break; /* Metal */
        default: *out_acoustic_reflect = 0.05f; *out_optical_f0 = 0.04f; break; /* Air */
    }
}

/* Cache-Aligned 4-Voice Parallel Spatial Audio Accumulator */
static inline void arrow_audio_mix_4voices_stereo(
    const float left_in[4], const float right_in[4], float master_gain,
    int16_t* out_l, int16_t* out_r
) {
    if (!left_in || !right_in || !out_l || !out_r) return;
    float sum_l = (left_in[0] + left_in[1] + left_in[2] + left_in[3]) * master_gain;
    float sum_r = (right_in[0] + right_in[1] + right_in[2] + right_in[3]) * master_gain;
    *out_l = (int16_t)(tanhf(sum_l) * 32767.0f);
    *out_r = (int16_t)(tanhf(sum_r) * 32767.0f);
}
#endif

#endif
