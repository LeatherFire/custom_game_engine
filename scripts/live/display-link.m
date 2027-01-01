// H16-B, macOS 14+. Linked only into the isolated presentation probes.
// ARC owns the delegate on the worker thread. The Rust surface owns another
// reference until unconfigure or drop. No callbacks into winit or the GPU queue.
#import <Foundation/Foundation.h>
#import <QuartzCore/CAMetalDisplayLink.h>
#import <QuartzCore/CAMediaTimingFunction.h>
#import <QuartzCore/CABase.h>
#import <Metal/Metal.h>
#include <stdatomic.h>

@interface LumaLink : NSObject <CAMetalDisplayLinkDelegate> {
@public
    NSCondition *gate;
    CAMetalDisplayLink *link;
    id<CAMetalDrawable> latest;
    double deadline, requested;
    BOOL stop, done;
    unsigned updates, delivered, expired, timeouts;
    unsigned capacity, pending, peak;
    atomic_uint scheduled, late;
}
- (void)run;
@end

@implementation LumaLink
- (void)metalDisplayLink:(CAMetalDisplayLink *)sender needsUpdate:(CAMetalDisplayLinkUpdate *)update {
    [gate lock];
    if (!stop) {
        updates++;
        // Never build a backlog if the CPU is busy. An idle editor must
        // not hold a drawable indefinitely.
        latest = CACurrentMediaTime() - requested < 0.05 ? update.drawable : nil;
        deadline = update.targetTimestamp;
        [gate signal];
    }
    [gate unlock];
}

- (void)run {
    @autoreleasepool {
        NSRunLoop *loop = NSRunLoop.currentRunLoop;
        link.delegate = self;
        [link addToRunLoop:loop forMode:NSDefaultRunLoopMode];
        for (;;) {
            @autoreleasepool {
                [loop runMode:NSDefaultRunLoopMode beforeDate:[NSDate dateWithTimeIntervalSinceNow:0.025]];
                [gate lock];
                BOOL finished = stop;
                [gate unlock];
                if (finished) break;
            }
        }
        [link invalidate];
        link = nil;
        [gate lock];
        latest = nil;
        done = YES;
        [gate signal];
        [gate unlock];
    }
}
@end

void *luma_link_start(CAMetalLayer *layer) {
    LumaLink *state = [LumaLink new];
    state->gate = [NSCondition new];
    const char *limit = getenv("LUMA_LINK_IN_FLIGHT");
    if (limit) {
        if (strcmp(limit, "2") != 0) return NULL;
        state->capacity = 2;
    }
    state->link = [[CAMetalDisplayLink alloc] initWithMetalLayer:layer];
    if (!state->link) return NULL;
    state->link.preferredFrameLatency = 2.0;
    NSThread *worker = [[NSThread alloc] initWithTarget:state selector:@selector(run) object:nil];
    worker.name = @"Luma Metal display link";
    worker.qualityOfService = NSQualityOfServiceUserInteractive;
    [worker start];
    fprintf(stderr, "LUMA_DISPLAY_LINK=%.1f\n", state->link.preferredFrameLatency);
    return (__bridge_retained void *)state;
}

void *luma_link_take(void *handle, double *target) {
    LumaLink *s = (__bridge LumaLink *)handle;
    [s->gate lock];
    s->requested = CACurrentMediaTime();
    NSDate *limit = [NSDate dateWithTimeIntervalSinceNow:0.05];
    id<CAMetalDrawable> drawable = nil;
    while (!s->stop) {
        if (s->latest && (!s->capacity || s->pending < s->capacity)) {
            if (s->deadline > CACurrentMediaTime()) {
                drawable = s->latest;
                s->latest = nil;
                *target = s->deadline;
                s->delivered++;
                break;
            }
            s->latest = nil;
            s->expired++;
        }
        if (![s->gate waitUntilDate:limit]) {
            s->timeouts++;
            break;
        }
    }
    [s->gate unlock];
    // +1, consumed by metal::MetalDrawable::from_ptr.
    return (__bridge_retained void *)drawable;
}

void luma_link_watch(void *handle, id<MTLCommandBuffer> buffer, double target) {
    LumaLink *s = (__bridge LumaLink *)handle;
    // At most two GPU frames submitted including the one being encoded.
    // The HAL uses one serial acquire/present loop. Count only submitted
    // presentations, so discarded or resized drawables never leak credit.
    if (s->capacity) {
        [s->gate lock];
        s->pending++;
        s->peak = MAX(s->peak, s->pending);
        [s->gate unlock];
        [buffer addCompletedHandler:^(id<MTLCommandBuffer> _) {
            [s->gate lock];
            s->pending--;
            [s->gate signal];
            [s->gate unlock];
        }];
    }
    [buffer addScheduledHandler:^(id<MTLCommandBuffer> _) {
        if (CACurrentMediaTime() > target) atomic_fetch_add(&s->late, 1);
        atomic_fetch_add(&s->scheduled, 1);
    }];
}

void luma_link_stop(void *handle) {
    LumaLink *s = (__bridge_transfer LumaLink *)handle;
    [s->gate lock];
    s->stop = YES;
    NSDate *limit = [NSDate dateWithTimeIntervalSinceNow:0.5];
    while (!s->done && [s->gate waitUntilDate:limit]) {}
    if (s->capacity) fprintf(stderr, "LUMA_LINK_QUEUE capacity=%u peak=%u\n", s->capacity, s->peak);
    fprintf(stderr, "LUMA_LINK_END updates=%u delivered=%u expired=%u timeout=%u scheduled=%u late=%u closed=%d\n",
        s->updates, s->delivered, s->expired, s->timeouts, atomic_load(&s->scheduled), atomic_load(&s->late), s->done);
    [s->gate unlock];
}
