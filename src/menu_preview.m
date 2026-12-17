#import <AppKit/AppKit.h>

typedef void (*AlloyMenuActionCallback)(const char *action);

static AlloyMenuActionCallback alloy_menu_action_callback = NULL;

@interface AlloyThemeMenuDelegate : NSObject <NSMenuDelegate>
@end

@implementation AlloyThemeMenuDelegate

- (void)menu:(NSMenu *)menu willHighlightItem:(NSMenuItem *)item {
    NSString *action = item.representedObject;
    if (alloy_menu_action_callback != NULL) {
        alloy_menu_action_callback(action != NULL ? action.UTF8String : "alloy.theme_restore");
    }
}

- (void)menuDidClose:(NSMenu *)menu {
    if (alloy_menu_action_callback != NULL) {
        alloy_menu_action_callback("alloy.theme_restore");
    }
}

@end

static AlloyThemeMenuDelegate *alloy_theme_menu_delegate = nil;

void alloy_menu_preview_install(const char *const *actions, size_t count, AlloyMenuActionCallback callback) {
    alloy_menu_action_callback = callback;
    if (alloy_theme_menu_delegate == nil) {
        alloy_theme_menu_delegate = [[AlloyThemeMenuDelegate alloc] init];
    }

    for (NSMenuItem *viewItem in NSApp.mainMenu.itemArray) {
        if (![viewItem.title isEqualToString:@"视图"]) {
            continue;
        }
        for (NSMenuItem *themeItem in viewItem.submenu.itemArray) {
            if (![themeItem.title isEqualToString:@"主题"]) {
                continue;
            }
            NSMenu *menu = themeItem.submenu;
            menu.delegate = alloy_theme_menu_delegate;
            NSUInteger limit = MIN((NSUInteger)count, (NSUInteger)menu.itemArray.count);
            for (NSUInteger index = 0; index < limit; index++) {
                NSMenuItem *item = menu.itemArray[index];
                item.representedObject = [NSString stringWithUTF8String:actions[index]];
            }
            return;
        }
    }
}
