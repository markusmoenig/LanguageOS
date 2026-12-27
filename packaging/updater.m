// SPDX-License-Identifier: MPL-2.0
#import <Sparkle/Sparkle.h>

static SPUStandardUpdaterController *controller;

void los_start_sparkle(void) {
    controller = [[SPUStandardUpdaterController alloc] initWithStartingUpdater:YES
                                                              updaterDelegate:nil
                                                           userDriverDelegate:nil];
}

void los_check_sparkle(void) {
    [controller checkForUpdates:nil];
}
