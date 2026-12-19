"""Personal Luros build: compile iOS host once, no APK AOT required."""
import hashlib
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
import tempfile
import zipfile

import build
import zalith
import jre
from patch_ipa import ENTRY, PLIST
DEX_HASH = '0741956682cd59c94d441cacee7cf1729d40627956068f3a52b31919e5727086'

BASE = 'Payload/ApkOnIphone.app/'
ID = 'vn.starling.droiddirect03'
ANGLE = 'https://github.com/godotengine/godot-angle-static/releases/download/chromium%2F7578/godot-angle-static-arm64-ios-release.zip'
ANGLE_HASH = 'ee57e8e6f6d5477abda3d3956d53e75f04357ddeec95fdfd877b03e000ab548f'
OUT = Path('DroidDirect03-142.ipa')
CORE = 'apk elf scan vm cpu simd linux load dl bionic proc binder sf af gralloc snap hle'
FRAMEWORKS = 'SafariServices UIKit Foundation UniformTypeIdentifiers QuartzCore CoreGraphics Metal IOSurface OpenGLES AVFoundation AVFAudio AudioToolbox BackgroundTasks CoreFoundation'


def modify(src):
    def edit(old, new):
        nonlocal src
        if src.count(old) != 1:
            raise ValueError('Unexpected LiquidAPK source: '+old)
        src = src.replace(old, new)
    edit('#define APP_NAME @"LiquidAPK"','#define APP_NAME @"DroidDirect 03"')
    edit('        [self resumeCompiles];', '''        // Install the verified APK once. Do not queue dex2oat on launch.
        [self append:@"Direct03 build 142 · snapshot guard"];
        if (![HDPrefs boolForKey:@"hd.modern137"] || ![AoiApp withPackage:@"com.movtery.zalithlauncher.v2"]) {
            @autoreleasepool {
                NSString *path = [NSBundle.mainBundle pathForResource:@"Zalith" ofType:@"apk"];
                NSError *error = nil;
                NSData *apk = path ? [NSData dataWithContentsOfFile:path options:NSDataReadingMappedIfSafe error:&error] : nil;
                NSString *reason = nil;
                AoiApp *installed = apk ? [AoiApp install:apk error:&reason] : nil;
                if (!installed) [self tell:@"Zalith" what:reason ?: error.localizedDescription ?: @"Missing APK"];
                else { [HDPrefs setBool:YES forKey:@"hd.modern137"]; [self append:@"Zalith 2.9.3 · Java 17/21/25"]; }
            }
            [self reload];
        }
        if ([HDPrefs boolForKey:@"hd.autoOpen"] && !aoi_android_compiling() && !self.presentedViewController) {
            AoiApp *last=[AoiApp withPackage:@"com.movtery.zalithlauncher.v2"];
            if (last && !self.runningPkg && !self.preparing) {
                // Disarm until a live session survives startup, avoiding restart loops.
                [HDPrefs setBool:NO forKey:@"hd.autoOpen"];
                [HDPrefs setBool:YES forKey:@"hd.rearmPending"];
                [self openApp:last]; return;
            }
        } else [HDPrefs removeObjectForKey:@"hd.rearmPending"];''')
    edit('if (!a.compiled) {                                   /* once, now: the card shows how far it is */',
         'if (!a.compiled && ![a.pkg isEqualToString:@"com.movtery.zalithlauncher.v2"]) {')
    edit('if ([a.pkg isEqualToString:self.runningPkg] || snap ||',
         'if (([a.pkg isEqualToString:@"com.movtery.zalithlauncher.v2"] && !mine) || [a.pkg isEqualToString:self.runningPkg] || snap ||')
    edit('        } else if ([st isEqualToString:@"failed"]) {', '''        } else if ([a.pkg isEqualToString:@"com.movtery.zalithlauncher.v2"]) {
            text = @"Chạm để mở · Java fast setup · 240 dpi";
        } else if ([st isEqualToString:@"failed"]) {''')
    edit('long w = lround((s.width - in.left - in.right) * 2), h = lround((s.height - in.top - in.bottom) * 2);',
         'long w = lround((s.width - in.left - in.right) * 1.5), h = lround((s.height - in.top - in.bottom) * 1.5);')
    edit('@"%ld %ld 320"','@"%ld %ld 240"')
    edit('@interface AoiScreen : UIImageView <UIKeyInput>', '''@interface AoiScreen : UIImageView <UIKeyInput>
@property(nonatomic) NSTimeInterval hdMoveTime;''')
    edit('    UITouch *t = touches.anyObject;', '''    UITouch *t = touches.anyObject;
    // Keep down, first move, release and cancel. Bound MOVE traffic to ~60 Hz.
    if (action == 2 && self.hdMoveTime && t.timestamp-self.hdMoveTime < 0.015) return YES;
    self.hdMoveTime = action == 2 ? t.timestamp : 0;''')
    edit('@property(atomic) BOOL onScreen;', '@property(nonatomic,strong) UIImage *pendingFrame;\n@property(atomic) BOOL onScreen;')
    edit('dispatch_async(dispatch_get_main_queue(), ^{ [vc showFrame:img]; });', """@synchronized(vc) {
            BOOL scheduled = vc.pendingFrame != nil;
            vc.pendingFrame = img;
            if (scheduled) return;
            if (!scheduled) dispatch_async(dispatch_get_main_queue(), ^{
                UIImage *latest;
                @synchronized(vc) { latest = vc.pendingFrame; vc.pendingFrame = nil; }
                if (vc.onScreen && latest) [vc showFrame:latest];
            });
        }""")
    edit('imageWithCGImage:cg scale:2 orientation:', 'imageWithCGImage:cg scale:1.5 orientation:')
    edit('- (void)openApp:(AoiApp *)a {', '''- (void)openApp:(AoiApp *)a {
    static BOOL staged = NO;
    if (!staged && [a.pkg isEqualToString:@"com.movtery.zalithlauncher.v2"]) {
        staged = YES;
        self.view.userInteractionEnabled = NO;
        [self append:@"Đang chuẩn bị Java 17/21/25…"];
        dispatch_async(self.work, ^{
            NSFileManager *fm = NSFileManager.defaultManager;
            NSString *base = [a.dir stringByAppendingPathComponent:@"data/com.movtery.zalithlauncher.v2/files/games/runtimes"];
            NSString *assets = [NSBundle.mainBundle.resourcePath stringByAppendingPathComponent:@"JRE"];
            NSMutableArray *notes = [NSMutableArray array];
            NSString *lw=[NSBundle.mainBundle.resourcePath stringByAppendingPathComponent:@"LWJGL"];
            NSString *target=[a.dir stringByAppendingPathComponent:@"data/com.movtery.zalithlauncher.v2/files/components/lwjgl"];
            NSString *rootPrefix=[a.dir.stringByResolvingSymlinksInPath stringByAppendingString:@"/"];
            NSUInteger copied=0,errors=0;
            for (NSString *rel in [fm enumeratorAtPath:lw]) {
                NSString *from=[lw stringByAppendingPathComponent:rel];
                NSString *to=[target stringByAppendingPathComponent:rel];
                BOOL directory=NO;
                if (![fm fileExistsAtPath:from isDirectory:&directory] || directory) continue;
                if (![[to stringByResolvingSymlinksInPath] hasPrefix:rootPrefix]) { errors++; continue; }
                if ([fm fileExistsAtPath:to]) continue; // Zalith validates existing files itself.
                if ([fm createDirectoryAtPath:to.stringByDeletingLastPathComponent withIntermediateDirectories:YES attributes:nil error:nil] &&
                    [fm copyItemAtPath:from toPath:to error:nil]) copied++;
                else errors++;
            }
            [notes addObject:[NSString stringWithFormat:@"LWJGL · %lu mới · %lu lỗi",(unsigned long)copied,(unsigned long)errors]];
            for (NSString *name in @[@"Internal-17",@"Internal-21",@"Internal-25"]) {
                NSString *src = [assets stringByAppendingPathComponent:name];
                NSString *dest = [base stringByAppendingPathComponent:name];
                if (![fm fileExistsAtPath:src]) {
                    [notes addObject:[name stringByAppendingString:@": thiếu trong IPA"]]; continue;
                }
                NSString *sandbox = [[a.dir stringByResolvingSymlinksInPath] stringByAppendingString:@"/"];
                if (![[dest stringByResolvingSymlinksInPath] hasPrefix:sandbox]) {
                    [notes addObject:[name stringByAppendingString:@": đường dẫn không hợp lệ"]]; continue;
                }
                BOOL (^complete)(NSString *) = ^BOOL(NSString *folder) {
                    for (NSString *part in @[@"version", @"release", @"lib/modules", @"bin/java", @"lib/server/libjvm.so", @"lib/libawt_xawt.so"]) {
                        NSString *file = [folder stringByAppendingPathComponent:part];
                        NSString *original = [src stringByAppendingPathComponent:part];
                        if (![[file stringByResolvingSymlinksInPath] hasPrefix:sandbox]) return NO;
                        NSDictionary *attrs = [fm attributesOfItemAtPath:file error:nil];
                        if (![attrs[NSFileType] isEqual:NSFileTypeRegular] || !attrs.fileSize ||
                            attrs.fileSize != [fm attributesOfItemAtPath:original error:nil].fileSize) return NO;
                        if (([part isEqual:@"version"] || [part isEqual:@"release"]) &&
                            ![fm contentsEqualAtPath:file andPath:original]) return NO;
                    }
                    return YES;
                };
                if (complete(dest)) {
                    [notes addObject:[name stringByAppendingString:@": đã kiểm tra, dùng lại"]]; continue;
                }
                NSString *tmp = [a.dir stringByAppendingPathComponent:NSUUID.UUID.UUIDString];
                NSError *err = nil;
                BOOL ok = [fm createDirectoryAtPath:base withIntermediateDirectories:YES attributes:nil error:&err]
                    && [fm copyItemAtPath:src toPath:tmp error:&err];
                if (ok) ok = complete(tmp);
                NSString *backup = [tmp stringByAppendingString:@".partial"];
                BOOL moved = NO;
                if (ok && [fm fileExistsAtPath:dest]) {
                    moved = [fm moveItemAtPath:dest toPath:backup error:&err]; ok = moved;
                }
                if (ok) ok = [fm moveItemAtPath:tmp toPath:dest error:&err];
                if (!ok && moved && ![fm moveItemAtPath:backup toPath:dest error:nil])
                    [notes addObject:[@"Bản cũ ở: " stringByAppendingString:backup]];
                if (ok && moved) [fm removeItemAtPath:backup error:nil];
                [fm removeItemAtPath:tmp error:nil];
                [notes addObject:[NSString stringWithFormat:@"%@: %@",name,ok ? @"ready" : (err.localizedDescription ?: @"failed")]];
            }
            dispatch_async(dispatch_get_main_queue(), ^{
                self.view.userInteractionEnabled = YES;
                for (NSString *note in notes) [self append:note];
                [self openApp:a];
            });
        });
        return;
    }''')
    edit('@implementation Launcher\n', '''#include "DirectTuning.inc"
@implementation Launcher
- (void)hdPanel {
    HDPanel *panel=[[HDPanel alloc] initWithStyle:UITableViewStyleInsetGrouped];
    panel.owner=self;
    [self presentViewController:[[UINavigationController alloc] initWithRootViewController:panel] animated:YES completion:nil];
}
''')
    edit('@[ head, self.list, self.empty ]', '@[ head, [self pill:@"Hiệu năng · 26.3" symbol:@"slider.horizontal.3" action:@selector(hdPanel)], self.list, self.empty ]')
    edit('    [self startWarm];','    if ([HDPrefs boolForKey:@"hd.warm"]) [self startWarm];')
    edit('    aoi_android_set_clipboard(clipboard_cb);','''    if ([HDPrefs boolForKey:@"hd.cpu"]) setenv("AOI_NO_GPU", "1", 1);
    aoi_android_set_clipboard(clipboard_cb);''')
    edit('if (!prev && !snap && self.warmRunning && !self.warmApp','if (!prev && !snap && self.warmRunning && !self.warmApp && [display isEqual:self.warmDisplay]')
    edit('    long w = lround((s.width - in.left - in.right) * 1.5), h = lround((s.height - in.top - in.bottom) * 1.5);', '''    CGFloat ratio = HDdpi()/160.0;
    long w=lround((s.width-in.left-in.right)*ratio), h=lround((s.height-in.top-in.bottom)*ratio);
    NSInteger mode=[HDPrefs objectForKey:@"hd.layout"] ? [HDPrefs integerForKey:@"hd.layout"] : 1;
    if ((mode==1 && w<h) || (mode==2 && w>h)) {long tmp=w;w=h;h=tmp;}''')
    edit('@"%ld %ld 240", w & ~1L, h & ~1L', '@"%ld %ld %ld", w & ~1L, h & ~1L, (long)HDdpi()')
    edit('· Java fast setup · 240 dpi','· Java fast setup')
    edit('@property(nonatomic,strong) UIImage *pendingFrame;', '@property(nonatomic,strong) UIImage *pendingFrame;\n@property(nonatomic) CFTimeInterval lastPresented;')
    edit('if (!scheduled) dispatch_async(dispatch_get_main_queue(), ^{','''NSInteger fps=vc.hdFrameLimit;
            double wait=fps ? MAX(0.0,vc.lastPresented+1.0/fps-CACurrentMediaTime()) : 0;
            if (!scheduled) dispatch_after(dispatch_time(DISPATCH_TIME_NOW,(int64_t)(wait*NSEC_PER_SEC)),dispatch_get_main_queue(), ^{''')
    edit('latest = vc.pendingFrame; vc.pendingFrame = nil;', 'latest = vc.pendingFrame; vc.pendingFrame = nil; vc.lastPresented=CACurrentMediaTime();')
    edit('self.log = [NSMutableString string];','self.log = [NSMutableString string]; HDwatch(self);')
    edit('NSLog(@"%@", line);','/* Keep diagnostics in the bounded app log only. */')
    edit('self.log.length > 400000','self.log.length > 131072')
    edit('CFDataRef d = CFDataCreate(NULL, px,', 'static CGColorSpaceRef rgb; static dispatch_once_t once; dispatch_once(&once, ^{ rgb=CGColorSpaceCreateDeviceRGB(); });\n        CFDataRef d = CFDataCreate(NULL, px,')
    edit('CGColorSpaceRef cs = CGColorSpaceCreateDeviceRGB();\n        CGImageRef cg = CGImageCreate(w, h, 8, 32, w * 4,','CGColorSpaceRef cs = CGColorSpaceRetain(rgb);\n        CGImageRef cg = CGImageCreate(w, h, 8, 32, w * 4,')
    edit('@interface ScreenVC : UIViewController', '''extern unsigned hdTakeSurfacePeak(void);
extern void hdSetPacing(int fps);
extern void hdRequestTrim(void);
@interface ScreenVC : UIViewController <UIDocumentPickerDelegate>
@property(atomic) NSInteger hdFrameLimit;
@property(nonatomic,strong) UILabel *hdHUD;
@property(nonatomic,strong) NSTimer *hdTimer;
@property(nonatomic) CFTimeInterval hdStart, hdOpened;
@property(nonatomic) unsigned hdImages;''')
    edit('    self.onScreen = YES;', '''    self.hdFrameLimit=[NSUserDefaults.standardUserDefaults integerForKey:@"hd.fps"];
    self.onScreen = YES;
    hdSetPacing(0);
    if (![self.app.pkg isEqualToString:@"com.movtery.zalithlauncher.v2"]) { aoi_android_redraw(); return; }
    hdSetPacing(self.hdPressure ? 20 : (int)self.hdFrameLimit);
    if (!self.hdHUD) {
        UILabel *hud=[UILabel new];
        hud.userInteractionEnabled=NO;
        hud.numberOfLines=2;
        hud.font=[UIFont monospacedDigitSystemFontOfSize:12 weight:UIFontWeightSemibold];
        hud.textColor=[UIColor colorWithRed:0.54 green:1 blue:0.81 alpha:1];
        hud.backgroundColor=[UIColor colorWithWhite:0 alpha:0.68];
        hud.layer.cornerRadius=7; hud.clipsToBounds=YES;
        hud.translatesAutoresizingMaskIntoConstraints=NO;
        [self.view addSubview:hud]; self.hdHUD=hud;
        UILayoutGuide *safe=self.view.safeAreaLayoutGuide;
        [NSLayoutConstraint activateConstraints:@[
            [hud.leadingAnchor constraintEqualToAnchor:safe.leadingAnchor constant:6],
            [hud.topAnchor constraintEqualToAnchor:safe.topAnchor constant:6],
            [hud.widthAnchor constraintEqualToConstant:164],
            [hud.heightAnchor constraintEqualToConstant:39]]];
    }
    self.hdHUD.hidden=[NSUserDefaults.standardUserDefaults boolForKey:@"hd.hideFPS"];
    self.hdHUD.text=@"  Zalith EGL  —\\n  Bridge  —";
    self.hdImages=0; hdTakeSurfacePeak(); self.hdOpened=self.hdStart=CACurrentMediaTime();
    [self.hdTimer invalidate];
    __weak ScreenVC *weakVC=self;
    self.hdTimer=[NSTimer timerWithTimeInterval:1 repeats:YES block:^(NSTimer *timer){
        ScreenVC *vc=weakVC;
        if (!vc || !vc.onScreen) { [timer invalidate]; return; }
        CFTimeInterval now=CACurrentMediaTime(), dt=now-vc.hdStart;
        unsigned guest=hdTakeSurfacePeak(), bridge=vc.hdImages;
        vc.hdImages=0; vc.hdStart=now;
        if (dt<=0 || UIApplication.sharedApplication.applicationState!=UIApplicationStateActive) {
            vc.hdHUD.text=@"  —"; return;
        }
        NSUserDefaults *prefs=NSUserDefaults.standardUserDefaults;
        if (bridge && [prefs boolForKey:@"hd.rearmPending"] && now-vc.hdOpened>150) {
            [prefs setBool:YES forKey:@"hd.autoOpen"];
            [prefs removeObjectForKey:@"hd.rearmPending"];
        }
        if (vc.hdHUD.hidden) return;
        NSString *egl=guest ? [NSString stringWithFormat:@"%.1f FPS",guest/dt] : @"—";
        vc.hdHUD.text=[NSString stringWithFormat:@"  Zalith EGL  %@\\n  Bridge  %.1f FPS",egl,bridge/dt];
    }];
    [NSRunLoop.mainRunLoop addTimer:self.hdTimer forMode:NSRunLoopCommonModes];''')
    edit('    self.onScreen = NO;', '''    self.onScreen = NO;
    [self.hdTimer invalidate]; self.hdTimer=nil;''')
    edit('    self.screen.image = img;', '    self.screen.image = img; self.hdImages++;')
    edit('dispatch_queue_create("aoi.app", DISPATCH_QUEUE_SERIAL)', 'dispatch_queue_create("aoi.app", dispatch_queue_attr_make_with_qos_class(DISPATCH_QUEUE_SERIAL,QOS_CLASS_USER_INITIATED,0))')
    edit('        char why[300];', '''        if ([a.pkg isEqual:@"com.movtery.zalithlauncher.v2"]) HDcollect(@"Zalith-Exit.txt");
        char why[300];''')
    edit('    if (!((__bridge ScreenVC *)ctx).onScreen) return;', '''    ScreenVC *visible=(__bridge ScreenVC *)ctx;
    if (!visible.onScreen || !px || !w || !h) return;
''' )
    edit('@implementation ScreenVC', '''#import <os/proc.h>
@implementation ScreenVC
- (void)hdToggleFPS:(UIButton *)button {
    self.hdHUD.hidden=!self.hdHUD.hidden;
    [NSUserDefaults.standardUserDefaults setBool:self.hdHUD.hidden forKey:@"hd.hideFPS"];
    [button setTitle:self.hdHUD.hidden ? @"Hiện FPS" : @"Ẩn FPS" forState:UIControlStateNormal];
}
- (void)hdSave:(UIButton *)button {
    if (!self.onScreen || !button.enabled) return;
    button.enabled=NO;
    [button setTitle:@"Đang lưu…" forState:UIControlStateNormal];
    NSString *path=[self.app.dir stringByAppendingString:@".snap"];
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0), ^{
        NSDate *started=[NSDate date];
        int rc=aoi_android_snapshot(25);
        NSDictionary *attrs=[NSFileManager.defaultManager attributesOfItemAtPath:path error:nil];
        BOOL ok=rc==0 && attrs.fileSize>0 && [attrs.fileModificationDate compare:started]!=NSOrderedAscending;
        dispatch_async(dispatch_get_main_queue(), ^{
            [button setTitle:ok ? @"Đã ghi phiên" : @"Chưa xác nhận" forState:UIControlStateNormal];
            button.enabled=YES;
        });
    });
}
- (void)hdClose { self.hdSheet.hidden=YES; }
- (void)hdOpen {
    self.hdSheet.hidden=NO;
    [self.view bringSubviewToFront:self.hdSheet];
    [self hdBudget];
}
- (void)hdChoice:(UISegmentedControl *)sender {
    NSArray *values=@[@0,@20,@30,@45,@60];
    self.hdFrameLimit=[values[sender.selectedSegmentIndex] integerValue];
    hdSetPacing(self.hdPressure ? 20 : (int)self.hdFrameLimit);
    [NSUserDefaults.standardUserDefaults setObject:values[sender.selectedSegmentIndex] forKey:@"hd.fps"];
}
- (void)hdScale:(UISlider *)slider {
    long percent=lround(slider.value);
    slider.value=percent;
    [NSUserDefaults.standardUserDefaults setInteger:lround(percent*3.2) forKey:@"hd.dpi"];
    self.hdScaleLabel.text=[NSString stringWithFormat:@"Độ phân giải %ld%% · lần mở sau",percent];
}
- (void)hdBudget {
    NSUInteger freeMB=os_proc_available_memory()/1048576;
    if (!freeMB) { self.hdMemory.text=@"Không đọc được ngân sách RAM"; return; }
    if (freeMB<256 && !self.hdPressure) {
        self.hdPressure=YES; hdRequestTrim(); hdSetPacing(20);
        NSURLCache *cache=NSURLCache.sharedURLCache;
        cache.memoryCapacity=MIN(cache.memoryCapacity,1048576);
    } else if (freeMB>448 && self.hdPressure) { self.hdPressure=NO; hdSetPacing((int)self.hdFrameLimit); }
    self.hdMemory.text=[NSString stringWithFormat:@"RAM còn cho app: %lu MiB · %@",(unsigned long)freeMB,self.hdPressure ? @"Giảm tải 20 FPS" : @"Bình thường"];
}
- (void)hdSetup {
    UIButton *handle=[UIButton buttonWithType:UIButtonTypeSystem];
    [handle setTitle:@"❯" forState:UIControlStateNormal];
    handle.backgroundColor=[UIColor colorWithWhite:0 alpha:0.65]; handle.tintColor=UIColor.systemMintColor;
    handle.layer.cornerRadius=9; handle.translatesAutoresizingMaskIntoConstraints=NO;
    [handle addTarget:self action:@selector(hdOpen) forControlEvents:UIControlEventTouchUpInside];
    UISwipeGestureRecognizer *swipe=[[UISwipeGestureRecognizer alloc] initWithTarget:self action:@selector(hdOpen)];
    swipe.direction=UISwipeGestureRecognizerDirectionRight; [handle addGestureRecognizer:swipe];
    [self.view addSubview:handle];
    UIStackView *sheet=[UIStackView new]; self.hdSheet=sheet;
    sheet.axis=UILayoutConstraintAxisVertical; sheet.spacing=5; sheet.layoutMarginsRelativeArrangement=YES;
    sheet.layoutMargins=UIEdgeInsetsMake(14,14,14,14); sheet.layer.cornerRadius=16;
    sheet.backgroundColor=[UIColor colorWithRed:0.05 green:0.08 blue:0.11 alpha:1];
    sheet.overrideUserInterfaceStyle=UIUserInterfaceStyleDark;
    sheet.translatesAutoresizingMaskIntoConstraints=NO; sheet.hidden=YES; [self.view addSubview:sheet];
    UILayoutGuide *g=self.view.safeAreaLayoutGuide;
    [NSLayoutConstraint activateConstraints:@[
        [handle.leadingAnchor constraintEqualToAnchor:g.leadingAnchor constant:4],
        [handle.centerYAnchor constraintEqualToAnchor:g.centerYAnchor],
        [handle.widthAnchor constraintEqualToConstant:26],[handle.heightAnchor constraintEqualToConstant:64],
        [sheet.leadingAnchor constraintEqualToAnchor:g.leadingAnchor constant:4],
        [sheet.centerYAnchor constraintEqualToAnchor:g.centerYAnchor],[sheet.widthAnchor constraintEqualToConstant:308]]];
    NSUserDefaults *prefs=NSUserDefaults.standardUserDefaults;
    for (NSInteger i=0;i<2;i++) {
        UILabel *title=[UILabel new]; title.font=[UIFont boldSystemFontOfSize:14];
        title.text=i ? @"FPS · 20/30 giảm cả nhịp Android" : @"Độ phân giải · lần mở Android sau";
        [sheet addArrangedSubview:title];
        if (!i) {
            self.hdScaleLabel=title;
            UISlider *slider=[UISlider new]; slider.minimumValue=10; slider.maximumValue=100;
            slider.value=lround(([prefs integerForKey:@"hd.dpi"] ?: 160)/3.2);
            [slider addTarget:self action:@selector(hdScale:) forControlEvents:UIControlEventValueChanged];
            [sheet addArrangedSubview:slider]; [self hdScale:slider]; continue;
        }
        UISegmentedControl *bar=[[UISegmentedControl alloc] initWithItems:@[@"Max",@"20",@"30",@"45",@"60"]];
        bar.selectedSegmentIndex=[@[@0,@20,@30,@45,@60] indexOfObject:@([prefs integerForKey:@"hd.fps"])];
        [bar addTarget:self action:@selector(hdChoice:) forControlEvents:UIControlEventValueChanged];
        [sheet addArrangedSubview:bar];
    }
    self.hdMemory=[UILabel new]; self.hdMemory.font=[UIFont systemFontOfSize:13]; self.hdMemory.numberOfLines=2;
    [sheet addArrangedSubview:self.hdMemory];
    UIStackView *actions=[UIStackView new]; actions.distribution=UIStackViewDistributionFillEqually;
    UIButton *save=[UIButton buttonWithType:UIButtonTypeSystem];
    [save setTitle:@"Lưu phiên" forState:UIControlStateNormal];
    [save addTarget:self action:@selector(hdSave:) forControlEvents:UIControlEventTouchUpInside];
    [actions addArrangedSubview:save];
    UIButton *fps=[UIButton buttonWithType:UIButtonTypeSystem];
    [fps setTitle:[NSUserDefaults.standardUserDefaults boolForKey:@"hd.hideFPS"] ? @"Hiện FPS" : @"Ẩn FPS" forState:UIControlStateNormal];
    [fps addTarget:self action:@selector(hdToggleFPS:) forControlEvents:UIControlEventTouchUpInside];
    [actions addArrangedSubview:fps];
    UIButton *close=[UIButton buttonWithType:UIButtonTypeSystem]; [close setTitle:@"Đóng" forState:UIControlStateNormal];
    [close addTarget:self action:@selector(hdClose) forControlEvents:UIControlEventTouchUpInside]; [actions addArrangedSubview:close]; [sheet addArrangedSubview:actions];
}
''')
    edit('@property(nonatomic) unsigned hdImages;', '''@property(nonatomic) unsigned hdImages;
@property(nonatomic,strong) UIStackView *hdSheet;
@property(nonatomic,strong) UILabel *hdMemory;
@property(nonatomic,strong) UILabel *hdScaleLabel;
@property(atomic) BOOL hdPressure;''')
    edit('    self.hdImages=0; hdTakeSurfacePeak();','    if (!self.hdSheet) [self hdSetup];\n    self.hdImages=0; hdTakeSurfacePeak();')
    edit('        unsigned guest=hdTakeSurfacePeak()', '        [vc hdBudget];\n        unsigned guest=hdTakeSurfacePeak()')
    edit('            double wait=fps ?', '            if (vc.hdPressure && (!fps || fps>20)) fps=20;\n            double wait=fps ?')
    # Match the guest surface rather than scaling into the safe area twice.
    edit('UIEdgeInsets in = self.view.window.safeAreaInsets;', 'UIEdgeInsets in = UIEdgeInsetsZero;')
    edit('    self.screen.userInteractionEnabled = YES;', '''    self.screen.layer.magnificationFilter=kCAFilterNearest;
    self.screen.userInteractionEnabled = YES;''')
    edit('self.screen.contentMode = UIViewContentModeScaleAspectFit;', 'self.screen.contentMode = UIViewContentModeScaleToFill;')
    start=src.index('    self.screen.translatesAutoresizingMaskIntoConstraints = NO;')
    end=src.index('    for (NSNumber *edge',start)
    edit(src[start:end],'''    [self.view addSubview:self.screen];
''')
    edit('- (void)hdClose {', '''- (BOOL)prefersStatusBarHidden { return YES; }
- (void)viewDidLayoutSubviews {
    [super viewDidLayoutSubviews];
    CGSize box=self.view.bounds.size, image=self.screen.image.size;
    BOOL turn=image.width>0 && (image.width>image.height)!=(box.width>box.height);
    self.screen.bounds=(CGRect){CGPointZero,turn ? CGSizeMake(box.height,box.width) : box};
    self.screen.center=CGPointMake(box.width/2,box.height/2);
    self.screen.transform=turn ? CGAffineTransformMakeRotation(image.width>image.height ? M_PI_2 : -M_PI_2) : CGAffineTransformIdentity;
}
- (void)hdClose {''')
    edit('self.screen.image = img; self.hdImages++;', '''if (!CGSizeEqualToSize(self.screen.image.size,img.size)) [self.view setNeedsLayout];
    self.screen.image = img; self.hdImages++;''')
    start=src.index('    CGFloat k = MIN(v.width / img.width')
    end=src.index('    return YES;',start)
    edit(src[start:end],'''    if (v.width<=0 || v.height<=0 || img.height<=0) return NO;
    CGPoint pt=[t locationInView:self];
    aoi_android_touch(action,pt.x*img.width*self.image.scale/v.width,pt.y*img.height*self.image.scale/v.height);
''')
    edit('#import <os/proc.h>', '''#import <os/proc.h>
#import <SafariServices/SafariServices.h>
''')
    edit('- (void)hdSetup {', '''- (void)hdTools:(UIButton *)button {
    [self hdClose];
    if (button.tag==0) { [self.screen becomeFirstResponder]; return; }
    [self.screen resignFirstResponder];
    if (button.tag==1) {
        UIDocumentPickerViewController *picker=[[UIDocumentPickerViewController alloc] initForOpeningContentTypes:@[UTTypeData] asCopy:YES];
        picker.delegate=self;
        [self presentViewController:picker animated:YES completion:nil];
        return;
    }
    SFSafariViewController *login=[[SFSafariViewController alloc] initWithURL:[NSURL URLWithString:@"https://www.microsoft.com/link"]];
    [self presentViewController:login animated:YES completion:nil];
}
- (void)documentPicker:(UIDocumentPickerViewController *)picker didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {
    NSURL *file=urls.firstObject;
    if (!file.isFileURL || !self.app.dir.length) return;
    NSString *base=self.app.dir.stringByResolvingSymlinksInPath;
    NSString *dir=[base stringByAppendingPathComponent:@"media/0/Download"];
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_UTILITY,0), ^{
        NSFileManager *fm=NSFileManager.defaultManager;
        NSError *err=nil;
        BOOL ok=[[dir stringByResolvingSymlinksInPath] hasPrefix:[base stringByAppendingString:@"/"]] &&
            [[fm attributesOfItemAtPath:file.path error:&err][NSFileType] isEqual:NSFileTypeRegular] &&
            [fm createDirectoryAtPath:dir withIntermediateDirectories:YES attributes:nil error:&err] &&
            [fm copyItemAtPath:file.path toPath:[dir stringByAppendingPathComponent:file.lastPathComponent] error:&err];
        dispatch_async(dispatch_get_main_queue(), ^{
            UIAlertController *notice=[UIAlertController alertControllerWithTitle:ok ? @"Đã chép vào Download" : @"Không thể nhập tệp" message:ok ? file.lastPathComponent : err.localizedDescription preferredStyle:UIAlertControllerStyleAlert];
            [notice addAction:[UIAlertAction actionWithTitle:@"OK" style:UIAlertActionStyleDefault handler:nil]];
            [self presentViewController:notice animated:YES completion:nil];
        });
    });
}
- (void)hdSetup {''')
    edit('    UIStackView *actions=[UIStackView new]; actions.distribution=UIStackViewDistributionFillEqually;', '''    UIStackView *tools=[UIStackView new]; tools.distribution=UIStackViewDistributionFillEqually;
    for (NSInteger n=0;n<3;n++) {
        UIButton *b=[UIButton buttonWithType:UIButtonTypeSystem]; b.tag=n;
        [b setTitle:@[@"Bàn phím",@"Nhập tệp",@"Microsoft"][n] forState:UIControlStateNormal];
        [b addTarget:self action:@selector(hdTools:) forControlEvents:UIControlEventTouchUpInside];
        [tools addArrangedSubview:b];
    }
    [sheet addArrangedSubview:tools];
    UIStackView *actions=[UIStackView new]; actions.distribution=UIStackViewDistributionFillEqually;''')
    return src


def tune_exit(src):
    marker='        c->exit_code = (int)a0;'
    if src.count(marker)!=1:
        raise ValueError('Unexpected guest exit path')
    return src.replace(marker, r'''        if (p->log && (a0 || nr == NR_exit_group)) {
            fprintf(p->log, "HD guest %s status=%d thread=%d pc=%llx lr=%llx\n",
                nr == NR_exit_group ? "exit_group" : "exit", (int)a0, (int)p->cur,
                (unsigned long long)c->pc, (unsigned long long)c->x[30]);
            fflush(p->log);
        }
''' + marker)


def tune_snapshot(src):
    # One buffer per save, not per directory on the 544 KiB iOS worker stack.
    start=src.index('static int save_tree(')
    end=src.index('static const char *save_data',start)
    body=src[start:end]
    for old,new in [
        ('const char *rel)', 'const char *rel, unsigned depth, char *buf)'),
        ('    snprintf(hp, sizeof hp, "%s%s", host, rel);', '    if (depth >= 48) return -1;\n    snprintf(hp, sizeof hp, "%s%s", host, rel);'),
        ('        snprintf(rp, sizeof rp, "%s/%s", rel, de->d_name);', '''        int len = snprintf(rp, sizeof rp, "%s/%s", rel, de->d_name);
        if (len < 0 || (size_t)len >= sizeof rp) { closedir(d); return -1; }'''),
        ('save_tree(f, host, rp)', 'save_tree(f, host, rp, depth + 1, buf)'),
        ('            char buf[65536];\n',''),
        ('size - done < sizeof buf ? (size_t)(size - done) : sizeof buf', 'size - done < 65536 ? (size_t)(size - done) : 65536')]:
        if body.count(old)!=1: raise ValueError('Unexpected snapshot source: '+old)
        body=body.replace(old,new)
    return src[:start]+body+src[end:].replace('    if (host[0] && save_tree(f, host, "")) return "app data changed while saving";', '''    if (host[0]) {
        char *scratch = malloc(65536);
        if (!scratch) return "snapshot buffer allocation failed";
        int failed = save_tree(f, host, "", 0, scratch);
        free(scratch);
        if (failed) return "snapshot failed: data changed or path too deep";
    }''')


def tune_sf(src):
    # Keep Android's physical display at 60 Hz. Pace one-shot requests on
    # whole display ticks; continuous rate subscriptions keep their ABI.
    marker='struct conn {'
    request='if (!c->oneshot) { c->oneshot = 1; c->next = t + PERIOD_NS - t % PERIOD_NS; }'
    if src.count(marker)!=1 or src.count(request)!=1:
        raise ValueError('Unexpected SurfaceFlinger source')
    return src.replace(marker, '''static unsigned hdDivisor = 1;
void hdSetPacing(int fps) {
    unsigned div = fps == 20 ? 3 : fps == 30 ? 2 : 1;
    __atomic_store_n(&hdDivisor, div, __ATOMIC_RELAXED);
}
static int64_t hdNextTick(int64_t t) {
    int64_t step = PERIOD_NS * __atomic_load_n(&hdDivisor, __ATOMIC_RELAXED);
    return t + step - t % step;
}
''' + marker).replace(request, '''if (!c->oneshot) {
            c->oneshot = 1;
            c->next = c->rate > 0 ? t + PERIOD_NS - t % PERIOD_NS : hdNextTick(t);
        }''')


def tune_gpu(src):
    # Preserve Android composition and pixel order; skip the extra staging row
    # for RGBA/RGBX. Only converted formats need scratch memory.
    def edit(old, new):
        nonlocal src
        if src.count(old) != 1:
            raise ValueError('Unexpected ANGLE bridge: '+old)
        src=src.replace(old,new)
    # Single host GL worker; never retain an oversized scratch allocation.
    edit('static struct surf surfs[MAXSURF];', '''static uint8_t *hdPixels;
static size_t hdCapacity;
static int hdTrim;
void hdRequestTrim(void) { __atomic_store_n(&hdTrim, 1, __ATOMIC_RELAXED); }
static void hdReleasePixels(void) {
    free(hdPixels); hdPixels=NULL; hdCapacity=0;
}
static uint8_t *hdAcquirePixels(size_t bytes) {
    if (__atomic_exchange_n(&hdTrim, 0, __ATOMIC_RELAXED)) hdReleasePixels();
    if (bytes > 8u*1024*1024) return malloc(bytes);
    if (bytes > hdCapacity) {
        hdReleasePixels();
        hdPixels=malloc(bytes);
        if (hdPixels) hdCapacity=bytes;
    }
    return hdPixels;
}
static struct surf surfs[MAXSURF];''')
    edit('    memset(surfs, 0, sizeof surfs);', '    hdReleasePixels();\n    memset(surfs, 0, sizeof surfs);')
    edit('        first_log = 1;', '        first_log = getenv("AOI_GL_FIRST") != NULL;')
    edit('    free(px); free(row);\n    return 1;', '''    if (px != hdPixels) free(px);
    free(row);
    return 1;''')
    edit('    uint8_t *px = malloc((size_t)w * (size_t)h * 4), *row = malloc((size_t)stride * 4);', '''    if (w <= 0 || h <= 0 || stride < w) return 0;
    int convert = format == 4 || format == 5;
    uint8_t *px = hdAcquirePixels((size_t)w * (size_t)h * 4);
    uint8_t *row = convert ? malloc((size_t)w * (size_t)bpp) : NULL;''')
    edit('if (!px || !row) { free(px);', 'if (!px || (convert && !row)) { if (px != hdPixels) free(px);')
    edit('} else memcpy(row, s, (size_t)w * 4);', '}')
    edit('(uint64_t)bpp, row, (uint64_t)w', '(uint64_t)bpp, convert ? row : s, (uint64_t)w')
    edit('    glReadPixels(0, 0, w, h, GL_RGBA, GL_UNSIGNED_BYTE, px);', '''    static int reported;
    if (!__atomic_exchange_n(&reported, 1, __ATOMIC_RELAXED)) {
        const GLubyte *renderer = glGetString(GL_RENDERER);
        const GLubyte *version = glGetString(GL_VERSION);
        say(p, "renderer=%s API=%s surface=%dx%d format=%d",
            renderer ? (const char *)renderer : "?", version ? (const char *)version : "?", w, h, format);
    }
    glReadPixels(0, 0, w, h, GL_RGBA, GL_UNSIGNED_BYTE, px);''')
    edit('static struct surf surfs[MAXSURF];', """static struct surf surfs[MAXSURF];
static unsigned hdCounts[MAXSURF];
// Count the busiest EGL surface, not the sum of overlapping windows.
unsigned hdTakeSurfacePeak(void) {
    unsigned peak=0;
    for (int i=0;i<MAXSURF;i++) {
        unsigned n=__atomic_exchange_n(&hdCounts[i],0,__ATOMIC_RELAXED);
        if (n>peak) peak=n;
    }
    return peak;
}""")
    edit('        ok = readback(p, sf, s[1], (int)s[2], (int)s[3]);', """        ok = readback(p, sf, s[1], (int)s[2], (int)s[3]);
        if (ok) __atomic_fetch_add(&hdCounts[sf-surfs],1,__ATOMIC_RELAXED);""")
    return src


def angle(work):
    cache = Path('angle-7578.zip')
    if cache.is_symlink(): raise ValueError("Không dùng symlink ANGLE")
    if not cache.exists() or cache.stat().st_size!=4087116 or hashlib.sha256(cache.read_bytes()).hexdigest()!=ANGLE_HASH:
        tmp = work/'angle.zip'
        subprocess.run(['curl','-q','-fsSL','--proto','=https','--retry','2','--max-filesize','5000000','-o',str(tmp),ANGLE],check=True)
        if hashlib.sha256(tmp.read_bytes()).hexdigest()!=ANGLE_HASH:
            raise ValueError('ANGLE checksum')
        tmp.replace(cache)
    if cache.stat().st_size!=4087116 or hashlib.sha256(cache.read_bytes()).hexdigest()!=ANGLE_HASH:
        raise ValueError('Sai angle-7578.zip')
    with zipfile.ZipFile(cache) as z:
        for lib in ('EGL','GLES','ANGLE'):
            name, = [n for n in z.namelist() if Path(n).name=='lib'+lib+'.ios.arm64.a']
            (work/('lib'+lib+'.a')).write_bytes(z.read(name))


def compile_host(work, clang, sdk):
    env = dict(os.environ,SDKROOT=sdk,PATH=str(Path(clang).parent)+':'+os.environ['PATH'])
    for key in ('CPATH','LIBRARY_PATH','C_INCLUDE_PATH','CPLUS_INCLUDE_PATH','OBJC_INCLUDE_PATH','DEVELOPER_DIR'):
        env.pop(key,None)
    base=[clang,'-target','arm64-apple-ios16.0','-isysroot',sdk,'-O2','-mcpu=apple-a12','-g0','-fblocks','-DAOI_GPU','-Iinclude']
    files=['ios/main.m','ios/androidtest.c','ios/gmptest.c','ios/vmprobe.c','gpu/angle_ios.cpp','gpu/host.c']+['core/'+n+'.c' for n in CORE.split()]
    log=Path('direct-build.log')
    with log.open('wb') as stream:
        def run(args):
            if subprocess.run(base+args,cwd=work,env=env,stdout=stream,stderr=subprocess.STDOUT).returncode:
                stream.flush()
                raise ValueError(log.read_text(errors='replace')[-1800:]+'\nXem direct-build.log')
        objects=[]
        for i,f in enumerate(files):
            print(i+1,'/',len(files),f,flush=True)
            flags=['-std=c++17'] if f.endswith('.cpp') else ['-std=gnu11']
            if f.endswith('.m'): flags.append('-fobjc-arc')
            obj=str(i)+'.o'
            run(flags+['-c',f,'-o',obj]);objects.append(obj)
        run(objects+['libEGL.a','libGLES.a','libANGLE.a']+[s for fw in FRAMEWORKS.split() for s in ('-framework',fw)]+['-lz','-lc++','-o','ApkOnIphone'])


def modern_copy(apk, dest):
    """Private guest copy only. Preserve alignment, not APK signing validity."""
    import struct
    old = b'assets/runtimes/jre-8/bin-arm64.tar.xz'
    new = old.replace(b'bin-arm64', b'off-arm64')
    shutil.copyfile(apk, dest)
    with zipfile.ZipFile(dest) as z:
        local = z.getinfo(old.decode()).header_offset
        central = z.start_dir
        for item in z.infolist():
            if item.header_offset == local:
                break
            central += 46 + len(item.filename.encode()) + len(item.extra) + len(item.comment)
    with dest.open('r+b') as f:
        for offset, size, field in [(local,30,26),(central,46,28)]:
            f.seek(offset)
            header=f.read(size)
            if struct.unpack_from('<H',header,field)[0]!=len(old) or f.read(len(old))!=old:
                raise ValueError('Unexpected APK layout')
            f.seek(offset+size)
            f.write(new)
    with zipfile.ZipFile(dest) as z:
        if old.decode() in z.namelist() or new.decode() not in z.namelist() or z.testzip():
            raise ValueError('Modern APK CRC')


def package(work, dex):
    if hashlib.sha256(dex).hexdigest()!=DEX_HASH: raise ValueError('DEX checksum')
    temp=work/OUT.name
    with zipfile.ZipFile(build.IPA) as src, zipfile.ZipFile(temp,'w') as dst:
        for key in (PLIST,ENTRY,BASE+'ApkOnIphone'):
            if src.namelist().count(key)!=1: raise ValueError(key)
        for info in src.infolist():
            n=info.filename
            if n==PLIST:
                data=plistlib.loads(src.read(n))
                data.update(CFBundleIdentifier=ID,CFBundleVersion='142',CFBundleName='DroidDirect03',CFBundleDisplayName='DroidDirect03',MinimumOSVersion='16.0')
                data['UISupportedInterfaceOrientations']=['UIInterfaceOrientation'+x for x in ('Portrait','LandscapeLeft','LandscapeRight')]
                data.pop('CFBundleURLTypes',None)
                data['BGTaskSchedulerPermittedIdentifiers']=[ID+'.compile.*']
                dst.writestr(info,plistlib.dumps(data))
            elif n==ENTRY: dst.writestr(info,dex)
            elif n==BASE+'ApkOnIphone': dst.writestr(info,(work/'ApkOnIphone').read_bytes())
            elif '/_CodeSignature/' not in n:
                with src.open(info) as a,dst.open(info,'w') as b: shutil.copyfileobj(a,b,524288)
        for file in (work/'JRE').rglob('*'):
            if file.is_file(): dst.write(file,BASE+file.relative_to(work).as_posix(),compress_type=zipfile.ZIP_DEFLATED,compresslevel=3)
        for file in (work/'LWJGL').rglob('*'):
            if file.is_file(): dst.write(file,BASE+file.relative_to(work).as_posix())
        dst.write(work/"modern.apk",BASE+'Zalith.apk',compress_type=zipfile.ZIP_STORED)
    with zipfile.ZipFile(temp) as z:
        if z.testzip() or z.read(ENTRY)!=dex or z.getinfo(BASE+'Zalith.apk').file_size!=zalith.SIZE: raise ValueError('IPA CRC')
        if z.read(BASE+'ApkOnIphone') != (work/'ApkOnIphone').read_bytes():
            raise ValueError('Sai executable')
        for runtime in (work/'JRE').glob('Internal-*'):
            for part in ('version','release','lib/modules','lib/server/libjvm.so','bin/java'):
                name=BASE+'JRE/'+runtime.name+'/'+part
                if z.getinfo(name).file_size != (runtime/part).stat().st_size:
                    raise ValueError('Sai JRE: '+name)
    temp.rename(OUT)


def main():
    if OUT.exists(): raise ValueError('Đổi tên IPA đầu ra cũ trước')
    clang=os.getenv('STUDIO_CLANG') or shutil.which('clang')
    sdks=sorted(p for p in (Path.cwd().parent.parent/'SDKs').glob('iphoneos*') if (p/'usr/include/c++/v1/vector').is_file())
    if not clang or not sdks: raise ValueError('Chạy trong Luros Projects/HorizonDroid với SDK iOS')
    with tempfile.TemporaryDirectory(dir='.') as d, zipfile.ZipFile(sys.argv[0]) as z:
        work=Path(d)
        for n in z.namelist():
            if n.startswith(('core/','gpu/','ios/','include/')): z.extract(n,work)
        android=work/'ios/androidtest.c'
        android.write_text(android.read_text().replace('"apk %lld %lld odex', '"hd142 apk %lld %lld odex'))
        sf=work/'core/sf.c'
        sf.write_text(tune_sf(sf.read_text()))
        proc=work/'core/proc.c'
        proc.write_text(tune_exit(proc.read_text()))
        snap=work/'core/snap.c'
        snap.write_text(tune_snapshot(snap.read_text()))
        gpu=work/'gpu/host.c'
        gpu.write_text(tune_gpu(gpu.read_text()))
        source=work/'ios/main.m'
        source.with_name('DirectTuning.inc').write_bytes(z.read('DirectTuning.inc'))
        source.write_text(modify(source.read_text()))
        angle(work)
        compile_host(work,clang,str(sdks[-1]).removeprefix('/rootfs'))
        build.fetch();zalith.main()
        modern_copy(zalith.NAME,work/"modern.apk")
        jre.stage_lwjgl(zalith.NAME,work/'LWJGL')
        jre.stage(zalith.NAME,work/'JRE')
        print('Đóng gói IPA…',flush=True)
        package(work,z.read('aoi.dex'))
        print('CRC OK · mở DroidDirect03-142.ipa bằng TrollStore')


if __name__=='__main__':
    try: main()
    except (ValueError,OSError,subprocess.CalledProcessError,zipfile.BadZipFile) as e: sys.exit(str(e))
