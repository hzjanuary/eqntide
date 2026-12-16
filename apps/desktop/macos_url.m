// AppKit delivers registered URLs as Apple events, outside winit's argument handling.
#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>

@interface EqnTideURLHandler : NSObject
@end

@implementation EqnTideURLHandler

+ (void)load {
    @autoreleasepool {
        [[NSNotificationCenter defaultCenter] addObserver:self
            selector:@selector(registerHandler:)
            name:NSApplicationWillFinishLaunchingNotification object:nil];
    }
}

+ (void)registerHandler:(NSNotification *)notification {
    [[NSAppleEventManager sharedAppleEventManager] setEventHandler:self
        andSelector:@selector(openURL:reply:) forEventClass:kInternetEventClass
        andEventID:kAEGetURL];
}

+ (void)openURL:(NSAppleEventDescriptor *)event reply:(NSAppleEventDescriptor *)reply {
    NSString *url = [event paramDescriptorForKeyword:keyDirectObject].stringValue;
    if (![url isEqualToString:@"eqntide://open"] &&
        ![url isEqualToString:@"eqntide://open?tab=batch"]) {
        return;
    }
    // Use the existing single-instance channel for focus and tab selection.
    NSTask *forward = [[NSTask alloc] init];
    forward.executableURL = NSBundle.mainBundle.executableURL;
    forward.arguments = @[url];
    NSError *error = nil;
    if (![forward launchAndReturnError:&error]) {
        NSLog(@"EqnTide could not forward an activation request: %@", error.localizedDescription);
    }
}
@end
