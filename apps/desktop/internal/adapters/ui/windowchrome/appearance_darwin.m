//go:build darwin && cgo

#import <AppKit/AppKit.h>
#include <stdint.h>

void folioWindowAppearance(uintptr_t handle, int dark, double red, double green, double blue, double alpha) {
    NSWindow *window = (NSWindow *)handle;
    void (^apply)(void) = ^{
        window.appearance = [NSAppearance appearanceNamed:dark ? NSAppearanceNameDarkAqua : NSAppearanceNameAqua];
        window.backgroundColor = [NSColor colorWithSRGBRed:red green:green blue:blue alpha:alpha];
        window.titlebarAppearsTransparent = YES;
    };
    if ([NSThread isMainThread]) {
        apply();
    } else {
        dispatch_async(dispatch_get_main_queue(), apply);
    }
}
