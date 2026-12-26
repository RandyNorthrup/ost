// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// TASK-1215's reproducer, built and run by tools/ci/userns-fork-test.sh.
//
// What Chromium's user-namespace check does, without Chromium: a shared
// library (built from this file with -DUSERNS_CALLER, as libQt6WebEngineCore
// is one) calls libc's clone(CLONE_NEWUSER | SIGCHLD) on a small stack, and
// the child allocates 21 bytes and ends, as Chromium's child does with
// "/proc/self/setgroups". Meanwhile other threads allocate and free without
// a pause, all in malloc's main arena (M_ARENA_MAX 1), so the clone often
// comes while one of them holds its lock. Each round gets a time limit:
//
//   userns-fork-test <rounds> [--refused]
//
// exit 0: every round's child ended in time; 1: a child hung (said, with
// the round), the hung child killed; 2: set-up error; 77: user namespaces
// refused here (clone's errno said), so nothing was tested.
// --refused: a seccomp filter first refuses new user namespaces (EPERM, as
// Flatpak's and container filters do); the program then prints clone's
// answer ("refused: errno <n>") and exits 0 if the answer is -1, 1 if not.
// The script compares that answer with and without OST's clone.

#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <signal.h>
#include <stdlib.h>
#include <sys/types.h>
#include <unistd.h>

#ifdef USERNS_CALLER

static int child(void *arg) {
    (void)arg;
    // Chromium's child: base::FilePath("/proc/self/setgroups"), 21 bytes.
    void *volatile p = malloc(21);
    (void)p;
    _exit(0);
}

// The caller in a shared library: its clone goes through the dynamic
// symbol, as WebEngine's does.
pid_t userns_caller_clone(void) {
    static char stack[64 * 1024] __attribute__((aligned(16)));
    return (pid_t)clone(child, stack + sizeof stack, CLONE_NEWUSER | SIGCHLD, NULL);
}

#else

#include <linux/audit.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <malloc.h>
#include <pthread.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <time.h>

pid_t userns_caller_clone(void);

static void *churn(void *arg) {
    unsigned n = (unsigned)(size_t)arg * 7919u + 1u;
    for (;;) {
        void *b[16];
        for (int i = 0; i < 16; i++) {
            n = n * 1103515245u + 12345u;
            b[i] = malloc(16 + (n >> 20) % 4096);
        }
        for (int i = 0; i < 16; i++) {
            free(b[i]);
        }
    }
    return NULL;
}

// EPERM for clone and unshare with CLONE_NEWUSER, ENOSYS for clone3 (so
// libc falls back to clone, where the flag can be read).
static int refuse_user_namespaces(void) {
    struct sock_filter f[] = {
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, arch)),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, AUDIT_ARCH_X86_64, 1, 0),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_clone3, 0, 1),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | ENOSYS),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_clone, 1, 0),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_unshare, 0, 3),
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, args[0])),
        BPF_JUMP(BPF_JMP | BPF_JSET | BPF_K, CLONE_NEWUSER, 0, 1),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | EPERM),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
    };
    struct sock_fprog prog = {.len = sizeof f / sizeof f[0], .filter = f};
    if (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0) {
        return -1;
    }
    return prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog);
}

static double now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec + (double)t.tv_nsec / 1e9;
}

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "usage: userns-fork-test <rounds> [--refused]\n");
        return 2;
    }
    long rounds = strtol(argv[1], NULL, 10);
    int refused = argc > 2 && strcmp(argv[2], "--refused") == 0;
    if (refused) {
        if (refuse_user_namespaces() != 0) {
            fprintf(stderr, "seccomp filter: %s\n", strerror(errno));
            return 2;
        }
        errno = 0;
        pid_t pid = userns_caller_clone();
        int e = errno;
        if (pid > 0) {
            int st;
            waitpid(pid, &st, 0);
            printf("refused: no, a child (%d)\n", (int)pid);
            return 1;
        }
        printf("refused: errno %d\n", e);
        return pid == -1 ? 0 : 1;
    }
    // One arena for every thread: the clone meets the threads' lock.
    if (mallopt(M_ARENA_MAX, 1) != 1) {
        fprintf(stderr, "mallopt(M_ARENA_MAX) refused\n");
        return 2;
    }
    pthread_t t[4];
    for (size_t i = 0; i < 4; i++) {
        if (pthread_create(&t[i], NULL, churn, (void *)i) != 0) {
            fprintf(stderr, "pthread_create failed\n");
            return 2;
        }
    }
    double start = now();
    for (long r = 1; r <= rounds; r++) {
        errno = 0;
        pid_t pid = userns_caller_clone();
        if (pid < 0) {
            printf("not tested: clone(CLONE_NEWUSER) refused here (errno %d, %s)\n", errno, strerror(errno));
            fflush(stdout);
            _exit(77);
        }
        // Each child gets 2 s to end.
        double limit = now() + 2.0;
        int st;
        pid_t got;
        while ((got = waitpid(pid, &st, WNOHANG)) == 0 && now() < limit) {
            usleep(200);
        }
        if (got == 0) {
            kill(pid, SIGKILL);
            waitpid(pid, &st, 0);
            printf("HUNG: round %ld's child didn't end in 2 s (%.1f s in)\n", r, now() - start);
            fflush(stdout);
            _exit(1);
        }
        if (got != pid || !WIFEXITED(st) || WEXITSTATUS(st) != 0) {
            printf("round %ld's child ended wrongly (status %d)\n", r, st);
            fflush(stdout);
            _exit(2);
        }
    }
    printf("CLEAN: %ld rounds, every child ended (%.1f s)\n", rounds, now() - start);
    fflush(stdout);
    // (The churning threads still run: _exit, not exit.)
    _exit(0);
}

#endif
