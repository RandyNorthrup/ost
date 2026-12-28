// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// WebEngine's user-namespace check through glibc's fork (TASK-1215).
//
// Chromium asks once at start whether it may use a user-namespace sandbox:
// Credentials::CanCreateProcessInNewUserNS calls base::ForkWithFlags(
// CLONE_NEWUSER | SIGCHLD), which calls libc's clone() with a small stack and
// longjmps back in the child. clone() runs no fork handlers and leaves
// malloc's locks as they were, so when another thread holds malloc's lock at
// that instant the child, whose first step allocates (the 21 bytes of
// "/proc/self/setgroups"), waits for it for good, and WebEngine's main
// thread waits for the child: OST never shows its window.
//
// libQt6WebEngineCore calls clone through its dynamic symbol, and the
// executable comes first in the lookup, so ost-desktop defines clone (and
// exports that one symbol, build.rs). Every call with other flags goes on
// unchanged to the next clone (libc's, or one preloaded before it). That one
// flag set is answered with glibc's fork(), which takes malloc's locks
// around the fork and resets them in the child, then unshare(CLONE_NEWUSER)
// in the child (allowed: the child is single-threaded). A refusal reaches
// the caller as clone's would: -1 with unshare's errno, read back through a
// pipe, the child reaped. On success the child runs fn(arg) as clone's
// child would, and the parent gets its pid. So Chromium learns what it
// learned before, and the sandbox it then picks is the same.
//
// Plain C, not C++: clone is variadic, and C++'s <sched.h> declares it
// noexcept.

#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <sched.h>
#include <signal.h>
#include <stdarg.h>
#include <stddef.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>
#ifdef OST_USERNS_CHECK_SWITCH
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#endif

typedef int (*clone_func)(int (*)(void *), void *, int, void *, ...);

// The next clone, found once at load (single-threaded), so the wrapper
// itself never calls the dynamic loader or allocates.
static clone_func next_clone;

#ifdef OST_USERNS_CHECK_SWITCH
// Test-harness builds only: OST_USERNS_CHECK=clone leaves the check to
// clone, as without this file (the comparison runs), and every check says
// on stderr which way it went and how long it took up to the child's end.
static int leave_to_clone;
#endif

__attribute__((constructor)) static void ost_userns_check_init(void) {
    next_clone = (clone_func)dlsym(RTLD_NEXT, "clone");
#ifdef OST_USERNS_CHECK_SWITCH
    const char *v = getenv("OST_USERNS_CHECK");
    leave_to_clone = v != NULL && strcmp(v, "clone") == 0;
#endif
}

#ifdef OST_USERNS_CHECK_SWITCH
// Waits up to 5 s for the child's end without reaping it (the caller reaps
// it next, as it would have) and says how long the check took, or that the
// child hadn't ended.
static void say_check(const char *how, const struct timespec *t0, pid_t pid) {
    int saved = errno;
    const char *end = "";
    struct timespec t1;
    clock_gettime(CLOCK_MONOTONIC, &t1);
    while (pid > 0) {
        siginfo_t si;
        si.si_pid = 0;
        if (waitid(P_PID, (id_t)pid, &si, WEXITED | WNOHANG | WNOWAIT) != 0 && errno != EINTR) {
            break;
        }
        clock_gettime(CLOCK_MONOTONIC, &t1);
        if (si.si_pid == pid) {
            break;
        }
        if (t1.tv_sec - t0->tv_sec >= 5) {
            end = " (the child hadn't ended)";
            break;
        }
        struct timespec nap = {0, 100000};
        nanosleep(&nap, NULL);
    }
    long us = (long)(t1.tv_sec - t0->tv_sec) * 1000000L + (t1.tv_nsec - t0->tv_nsec) / 1000L;
    char line[128];
    int n = snprintf(line, sizeof line, "userns check: %s, %ld us%s\n", how, us, end);
    if (n > 0) {
        ssize_t w = write(2, line, (size_t)n < sizeof line ? (size_t)n : sizeof line - 1);
        (void)w;
    }
    errno = saved;
}
#endif

// fork(), then the new user namespace in the child; see the top.
static int userns_fork(int (*fn)(void *), void *arg) {
    int p[2];
    if (pipe2(p, O_CLOEXEC) != 0) {
        return -2; // (no pipe: the caller leaves it to clone)
    }
    pid_t pid = fork();
    if (pid < 0) {
        int e = errno;
        close(p[0]);
        close(p[1]);
        errno = e;
        return -1;
    }
    if (pid == 0) {
        close(p[0]);
        if (unshare(CLONE_NEWUSER) != 0) {
            int e = errno;
            ssize_t w;
            do {
                w = write(p[1], &e, sizeof e);
            } while (w < 0 && errno == EINTR);
            _exit(1);
        }
        close(p[1]);
        _exit(fn(arg));
    }
    close(p[1]);
    int e = 0;
    ssize_t r;
    do {
        r = read(p[0], &e, sizeof e);
    } while (r < 0 && errno == EINTR);
    close(p[0]);
    if (r == (ssize_t)sizeof e) {
        // Refused: the child is gone; the caller hears clone's answer.
        int st;
        while (waitpid(pid, &st, 0) < 0 && errno == EINTR) {
        }
        errno = e;
        return -1;
    }
    return pid;
}

int clone(int (*fn)(void *), void *stack, int flags, void *arg, ...) {
    // The optional arguments, passed on as they came (libc's clone reads
    // them only for the flags that name them).
    va_list ap;
    va_start(ap, arg);
    pid_t *ptid = va_arg(ap, pid_t *);
    void *tls = va_arg(ap, void *);
    pid_t *ctid = va_arg(ap, pid_t *);
    va_end(ap);
    if (next_clone == NULL) {
        // (A call before this file's constructor ran, from another
        // library's: still single-threaded then.)
        next_clone = (clone_func)dlsym(RTLD_NEXT, "clone");
        if (next_clone == NULL) {
            errno = ENOSYS;
            return -1;
        }
    }
    if (flags != (CLONE_NEWUSER | SIGCHLD) || fn == NULL) {
        return next_clone(fn, stack, flags, arg, ptid, tls, ctid);
    }
#ifdef OST_USERNS_CHECK_SWITCH
    struct timespec t0;
    clock_gettime(CLOCK_MONOTONIC, &t0);
    if (leave_to_clone) {
        int pid = next_clone(fn, stack, flags, arg, ptid, tls, ctid);
        say_check("clone", &t0, pid);
        return pid;
    }
#endif
    int pid = userns_fork(fn, arg);
    if (pid == -2) {
        pid = next_clone(fn, stack, flags, arg, ptid, tls, ctid);
    }
#ifdef OST_USERNS_CHECK_SWITCH
    say_check("fork", &t0, pid);
#endif
    return pid;
}
