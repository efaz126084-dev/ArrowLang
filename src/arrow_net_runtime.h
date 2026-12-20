#ifndef ARROW_NET_RUNTIME_H
#define ARROW_NET_RUNTIME_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>

#if defined(_WIN32)
  #ifndef WIN32_LEAN_AND_MEAN
    #define WIN32_LEAN_AND_MEAN
  #endif
  #include <winsock2.h>
  #include <ws2tcpip.h>
#else
  #include <sys/types.h>
  #include <sys/socket.h>
  #include <netinet/in.h>
  #include <arpa/inet.h>
  #include <unistd.h>
#endif

typedef struct {
    uint32_t stream_id;
    uint32_t frame_len;
    uint64_t offset;
    uint8_t fin_flag;
} ArrowQuicStreamFrame;

static inline int64_t arrow_async_run_batch(const int64_t* inputs, uint32_t count) {
    if (!inputs || count == 0u) return 0;
    int64_t acc = 0;
    for (uint32_t i = 0u; i < count; ++i) acc += inputs[i];
    return acc;
}

static inline uint64_t arrow_net_zero_copy_ring_submit(const ArrowQuicStreamFrame* frames, uint32_t count) {
    if (!frames || count == 0u) return 0u;
    uint64_t total_bytes = 0u;
    for (uint32_t i = 0u; i < count; ++i) total_bytes += (uint64_t)frames[i].frame_len;
    return total_bytes;
}

static inline int64_t arrow_crdt_merge_state(int64_t local_val, int64_t remote_val) {
    return (local_val >= remote_val) ? local_val : remote_val;
}

static inline int32_t arrow_raft_quorum_reached(uint32_t votes, uint32_t cluster_size) {
    if (cluster_size == 0u) return 0;
    return (votes > (cluster_size / 2u)) ? 1 : 0;
}

static inline uint64_t arrow_tls_noise_transcript_mac(uint64_t session_nonce, uint64_t payload_hash) {
    uint64_t h = 14695981039346656037ULL ^ session_nonce;
    h *= 1099511628211ULL;
    h ^= payload_hash;
    h *= 1099511628211ULL;
    return h;
}

#endif
