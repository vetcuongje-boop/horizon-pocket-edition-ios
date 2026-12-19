#import <UIKit/UIKit.h>
#import <PhotosUI/PhotosUI.h>
#import <ImageIO/ImageIO.h>
#import <UserNotifications/UserNotifications.h>
#import "Watch.h"
#import <WebKit/WebKit.h>

static NSString *const ABPosition = @"vn.lvc38.ArenaBubble.position";
static NSString *const ABHome = @"https://arena.ai/";
static BOOL ABArena(NSURL *url) {
    NSString *host = url.host.lowercaseString;
    return [url.scheme.lowercaseString isEqualToString:@"https"] &&
        ([host isEqualToString:@"arena.ai"] || [host hasSuffix:@".arena.ai"]) &&
        (!url.port || url.port.integerValue == 443);
}

// A transparent container, not another key window. Browser gestures outside
// the visible controls still reach Gecko, even while the panel is expanded.
@interface LVCBridge : NSObject <WKScriptMessageHandler>
@property(nonatomic,weak) id owner;
@end
@interface LVCBubble : UIView <WKNavigationDelegate,PHPickerViewControllerDelegate>
@property(nonatomic,strong) UIImageView *wall;
@property(nonatomic,strong) UIView *badge;
@property(nonatomic,strong) NSTimer *idle;
@property(nonatomic) NSTimeInterval lastUse;
@property(nonatomic) UIBackgroundTaskIdentifier task;
@property(nonatomic) BOOL pending;
@property(nonatomic,strong) NSURL *lastPage;
- (void)status:(WKScriptMessage *)message;
@property(nonatomic,strong) UIButton *head;
@property(nonatomic,strong) UIView *panel;
@property(nonatomic,strong) UILabel *title;
@property(nonatomic,strong) UIStackView *bar;
@property(nonatomic,strong) WKWebView *web;
@property(nonatomic) CGFloat fraction;
@property(nonatomic) BOOL left,dragging;
@property(nonatomic) CGPoint start;
@property(nonatomic) CGRect keyboard;
@end
@implementation LVCBridge
- (void)userContentController:(WKUserContentController *)c didReceiveScriptMessage:(WKScriptMessage *)m { [self.owner status:m]; }
@end
@implementation LVCBubble
- (void)dealloc { [_idle invalidate]; if(_task!=UIBackgroundTaskInvalid)[UIApplication.sharedApplication endBackgroundTask:_task]; }
- (void)note:(NSString *)event {
    NSString *line=[NSString stringWithFormat:@"%@  %@",[NSDateFormatter localizedStringFromDate:NSDate.date dateStyle:NSDateFormatterShortStyle timeStyle:NSDateFormatterMediumStyle],event];
    NSMutableArray *logs=[[NSUserDefaults.standardUserDefaults arrayForKey:@"ABLogs"] mutableCopy] ?: [NSMutableArray array];
    [logs addObject:line]; while(logs.count>24)[logs removeObjectAtIndex:0];
    [NSUserDefaults.standardUserDefaults setObject:logs forKey:@"ABLogs"];
}
- (void)active {
    _lastUse=NSDate.date.timeIntervalSince1970;
    if(!_idle && _web){
        __weak LVCBubble *weak=self;
        _idle=[NSTimer scheduledTimerWithTimeInterval:5 repeats:YES block:^(NSTimer *t){if(!weak)[t invalidate];else [weak checkIdle];}];
    }
}
- (void)checkIdle {
    if(_web && NSDate.date.timeIntervalSince1970-_lastUse>=300){[self note:@"Đã đóng sau 5 phút"];[self discard];}
}
- (void)endTask {
    if(_task!=UIBackgroundTaskInvalid){UIBackgroundTaskIdentifier t=_task;_task=UIBackgroundTaskInvalid;[UIApplication.sharedApplication endBackgroundTask:t];}
}
- (void)foreground:(NSNotification *)n { [self endTask]; [self checkIdle]; }
- (void)background:(NSNotification *)n {
    [self collapse];
    if(!_pending || !_web || _task!=UIBackgroundTaskInvalid || ![NSUserDefaults.standardUserDefaults boolForKey:@"ABBackground"])return;
    __weak LVCBubble *weak=self;
    _task=[UIApplication.sharedApplication beginBackgroundTaskWithName:@"Arena reply" expirationHandler:^{
        [weak note:@"iOS hết thời gian nền"]; [weak endTask];
    }];
    [self note:_task==UIBackgroundTaskInvalid?@"iOS từ chối chạy nền":@"Đang chờ ở nền"];
}
- (void)status:(WKScriptMessage *)m {
    if(m.webView!=_web || !m.frameInfo.mainFrame || !ABArena(m.frameInfo.request.URL) || ![m.body isKindOfClass:NSString.class])return;
    NSString *state=m.body;
    if([state isEqual:@"activity"]){[self active];return;}
    if([state isEqual:@"sent"]){_pending=YES;[self active];_title.text=@"Đang chờ…";return;}
    if(!_pending)return;
    _pending=NO;_title.text=@"arena.ai";
    if([state isEqual:@"done"]){
        _title.text=@"Đã trả lời";_badge.hidden=!_panel.hidden;
        if([NSUserDefaults.standardUserDefaults boolForKey:@"ABNotify"]){
            UNMutableNotificationContent *content=[UNMutableNotificationContent new];
            content.title=@"Arena.ai";content.body=@"Arena đã trả lời. Mở Reynard để xem.";content.sound=UNNotificationSound.defaultSound;
            UNNotificationRequest *request=[UNNotificationRequest requestWithIdentifier:NSUUID.UUID.UUIDString content:content trigger:nil];
            [UNUserNotificationCenter.currentNotificationCenter addNotificationRequest:request withCompletionHandler:^(NSError *error){dispatch_async(dispatch_get_main_queue(), ^{
                if(error)[self note:[NSString stringWithFormat:@"Thông báo lỗi %ld",(long)error.code]];
                if(!self.pending)[self endTask];
            });}];return;
        }
    } else if([state isEqual:@"unknown"])[self note:@"Không nhận diện được phản hồi"];
    [self endTask];
}
- (UIViewController *)presenter {
    UIViewController *vc=self.window.rootViewController;while(vc.presentedViewController)vc=vc.presentedViewController;return vc;
}
- (void)show:(UIAlertController *)alert {
    alert.popoverPresentationController.sourceView=_bar;alert.popoverPresentationController.sourceRect=_bar.bounds;
    [[self presenter] presentViewController:alert animated:YES completion:nil];
}
- (void)styleBubble {
    NSUserDefaults *p=NSUserDefaults.standardUserDefaults;
    CGFloat d=[p floatForKey:@"ABSize"];
    _head.bounds=CGRectMake(0,0,d,d);_head.layer.cornerRadius=[p boolForKey:@"ABSquare"]?10:d/2;
    _head.titleLabel.font=[UIFont boldSystemFontOfSize:d*0.21];
    _head.alpha=[p floatForKey:@"ABAlpha"];
    _wall.frame=_head.bounds;_wall.layer.cornerRadius=_head.layer.cornerRadius;
    _badge.frame=CGRectMake(d-12,0,13,13);
    [self setNeedsLayout];
}
- (void)quick:(UILongPressGestureRecognizer *)g {
    if(g.state==UIGestureRecognizerStateBegan)[self sliders];
}
- (void)adjust:(UISlider *)slider {
    [NSUserDefaults.standardUserDefaults setFloat:slider.value forKey:slider.accessibilityIdentifier];
    [self styleBubble];
}
- (void)sliders {
    UIViewController *sheet=[UIViewController new];
    sheet.view.backgroundColor=UIColor.secondarySystemBackgroundColor;
    UIStackView *stack=[UIStackView new];stack.axis=UILayoutConstraintAxisVertical;stack.spacing=6;
    stack.translatesAutoresizingMaskIntoConstraints=NO;[sheet.view addSubview:stack];
    [NSLayoutConstraint activateConstraints:@[[stack.topAnchor constraintEqualToAnchor:sheet.view.safeAreaLayoutGuide.topAnchor constant:24],[stack.leftAnchor constraintEqualToAnchor:sheet.view.leftAnchor constant:24],[stack.rightAnchor constraintEqualToAnchor:sheet.view.rightAnchor constant:-24]]];
    for(NSArray *row in @[@[@"ABSize",@"Kích thước bong bóng",@"circle",@44,@88],@[@"ABAlpha",@"Độ hiện",@"sun.max",@0.2,@1],@[@"ABScale",@"Cửa sổ chat",@"rectangle.expand.vertical",@0.65,@1],@[@"ABSpeed",@"Độ nhạy kéo",@"hand.draw",@0.5,@2]]){
        UILabel *label=[UILabel new];label.text=row[1];
        UIStackView *header=[[UIStackView alloc] initWithArrangedSubviews:@[[[UIImageView alloc] initWithImage:[UIImage systemImageNamed:row[2]] ?: [UIImage systemImageNamed:@"rectangle"]],label]];
        header.spacing=10;header.alignment=UIStackViewAlignmentCenter;[stack addArrangedSubview:header];
        UISlider *s=[UISlider new];s.minimumValue=[row[3] floatValue];s.maximumValue=[row[4] floatValue];s.accessibilityIdentifier=row[0];s.accessibilityLabel=row[1];s.value=[NSUserDefaults.standardUserDefaults floatForKey:row[0]];
        [s addTarget:self action:@selector(adjust:) forControlEvents:UIControlEventValueChanged];[stack addArrangedSubview:s];
    }
    UIButton *tab=[UIButton buttonWithType:UIButtonTypeSystem];[tab setTitle:@"Nhắn ở thẻ Reynard đang mở" forState:UIControlStateNormal];
    [tab addAction:[UIAction actionWithHandler:^(UIAction *a){[self collapse];[[self presenter] dismissViewControllerAnimated:YES completion:nil];}] forControlEvents:UIControlEventTouchUpInside];[stack addArrangedSubview:tab];
    UIButton *more=[UIButton buttonWithType:UIButtonTypeSystem];[more setTitle:@"⚙ Cài đặt" forState:0];[more addAction:[UIAction actionWithHandler:^(UIAction *a){[[self presenter] dismissViewControllerAnimated:YES completion:^{[self settings];}];}] forControlEvents:UIControlEventTouchUpInside];[stack addArrangedSubview:more];
    sheet.sheetPresentationController.prefersGrabberVisible=YES;
    sheet.sheetPresentationController.detents=@[UISheetPresentationControllerDetent.mediumDetent,UISheetPresentationControllerDetent.largeDetent];
    [[self presenter] presentViewController:sheet animated:YES completion:nil];
}
- (void)settings {
    [self active];
    NSUserDefaults *p=NSUserDefaults.standardUserDefaults;
    UIAlertController *a=[UIAlertController alertControllerWithTitle:@"Arena Bubble 0.4" message:@"Giữ bong bóng để kéo chỉnh • Tự đóng sau 5 phút không dùng" preferredStyle:UIAlertControllerStyleActionSheet];
    void (^add)(NSString *,dispatch_block_t)=^(NSString *label,dispatch_block_t action){
        [a addAction:[UIAlertAction actionWithTitle:label style:UIAlertActionStyleDefault handler:^(UIAlertAction *v){action();[self styleBubble];}]];
    };
    add(@"WebView cũ (thử nghiệm)",^{[self expand];});
    add(@"Kích thước, độ mờ và cảm ứng",^{[self sliders];});
    add([p boolForKey:@"ABSquare"]?@"Đổi thành hình tròn":@"Đổi thành hình vuông",^{[p setBool:![p boolForKey:@"ABSquare"] forKey:@"ABSquare"];});
    add(@"Chọn ảnh nền bong bóng",^{[self chooseImage];});
    if(_wall.image)add(@"Xoá ảnh nền",^{self.wall.image=nil;[p removeObjectForKey:@"ABImage"];});
    add([p boolForKey:@"ABBackground"]?@"Tắt chờ nền":@"Bật chờ nền",^{[p setBool:![p boolForKey:@"ABBackground"] forKey:@"ABBackground"];});
    add([p boolForKey:@"ABNotify"]?@"Tắt thông báo":@"Bật thông báo",^{
        if([p boolForKey:@"ABNotify"]){[p setBool:NO forKey:@"ABNotify"];return;}
        [UNUserNotificationCenter.currentNotificationCenter requestAuthorizationWithOptions:UNAuthorizationOptionAlert|UNAuthorizationOptionSound completionHandler:^(BOOL ok,NSError *err){dispatch_async(dispatch_get_main_queue(), ^{
            [p setBool:ok forKey:@"ABNotify"];[self note:ok?@"Đã bật thông báo":@"Kiểm tra quyền thông báo Reynard"];
        });}];
    });
    add(@"Nhật ký lỗi",^{
        NSString *log=[[p arrayForKey:@"ABLogs"] componentsJoinedByString:@"\n"];
        UIAlertController *view=[UIAlertController alertControllerWithTitle:@"Nhật ký" message:log.length?log:@"Chưa có sự kiện" preferredStyle:UIAlertControllerStyleAlert];
        [view addAction:[UIAlertAction actionWithTitle:@"Xoá" style:UIAlertActionStyleDestructive handler:^(UIAlertAction *v){[p removeObjectForKey:@"ABLogs"];}]];
        [view addAction:[UIAlertAction actionWithTitle:@"Đóng" style:UIAlertActionStyleCancel handler:nil]];[self show:view];
    });
    [a addAction:[UIAlertAction actionWithTitle:@"Đóng" style:UIAlertActionStyleCancel handler:nil]];[self show:a];
}
- (void)chooseImage {
    PHPickerConfiguration *cfg=[PHPickerConfiguration new];cfg.filter=PHPickerFilter.imagesFilter;cfg.selectionLimit=1;
    PHPickerViewController *picker=[[PHPickerViewController alloc] initWithConfiguration:cfg];picker.delegate=self;
    [[self presenter] presentViewController:picker animated:YES completion:nil];
}
- (void)picker:(PHPickerViewController *)picker didFinishPicking:(NSArray<PHPickerResult *> *)results {
    [picker dismissViewControllerAnimated:YES completion:nil];
    [results.firstObject.itemProvider loadFileRepresentationForTypeIdentifier:@"public.image" completionHandler:^(NSURL *url,NSError *err){
        CGImageSourceRef src=url?CGImageSourceCreateWithURL((__bridge CFURLRef)url,NULL):NULL;
        NSDictionary *opts=@{(__bridge NSString *)kCGImageSourceCreateThumbnailFromImageAlways:@YES,(__bridge NSString *)kCGImageSourceCreateThumbnailWithTransform:@YES,(__bridge NSString *)kCGImageSourceThumbnailMaxPixelSize:@208};
        CGImageRef thumb=src?CGImageSourceCreateThumbnailAtIndex(src,0,(__bridge CFDictionaryRef)opts):NULL;
        UIImage *img=thumb?[UIImage imageWithCGImage:thumb]:nil;
        if(thumb)CGImageRelease(thumb);if(src)CFRelease(src);
        dispatch_async(dispatch_get_main_queue(), ^{if(!img){[self note:@"Lỗi đọc ảnh"];return;}self.wall.image=img;[NSUserDefaults.standardUserDefaults setObject:UIImagePNGRepresentation(img) forKey:@"ABImage"];});
    }];
}

- (UIView *)hitTest:(CGPoint)p withEvent:(UIEvent *)e {
    UIView *hit=[super hitTest:p withEvent:e];
    if(hit && hit!=self && e.type==UIEventTypeTouches && !_panel.hidden)[self active];
    return hit==self ? nil : hit;
}
- (UIButton *)button:(NSString *)symbol label:(NSString *)label action:(SEL)action {
    UIButton *b=[UIButton buttonWithType:UIButtonTypeSystem];
    b.tintColor=UIColor.whiteColor;
    [b setImage:[UIImage systemImageNamed:symbol] forState:UIControlStateNormal];
    b.accessibilityLabel=label;
    [b addTarget:self action:action forControlEvents:UIControlEventTouchUpInside];
    return b;
}
- (instancetype)initWithFrame:(CGRect)frame {
    if (!(self=[super initWithFrame:frame])) return nil;
    _task=UIBackgroundTaskInvalid;
    [NSUserDefaults.standardUserDefaults registerDefaults:@{@"ABSize":@52,@"ABAlpha":@1,@"ABSpeed":@1,@"ABScale":@1,@"ABBackground":@YES}];
    self.autoresizingMask=UIViewAutoresizingFlexibleWidth|UIViewAutoresizingFlexibleHeight;
    NSDictionary *pos=[NSUserDefaults.standardUserDefaults dictionaryForKey:ABPosition];
    _left=[pos[@"left"] boolValue]; _fraction=pos ? [pos[@"y"] doubleValue] : 0.56;
    _panel=[UIView new]; _panel.hidden=YES; _panel.clipsToBounds=YES;
    _panel.layer.cornerRadius=20; _panel.backgroundColor=[UIColor colorWithWhite:0.09 alpha:1];
    _panel.layer.borderColor=[UIColor colorWithWhite:0.35 alpha:1].CGColor; _panel.layer.borderWidth=1;
    [self addSubview:_panel];
    _title=[UILabel new]; _title.textColor=UIColor.whiteColor; _title.font=[UIFont boldSystemFontOfSize:15];
    [_panel addSubview:_title];
    _bar=[[UIStackView alloc] initWithArrangedSubviews:@[
        [self button:@"gearshape" label:@"Cài đặt" action:@selector(settings)],
        [self button:@"arrow.clockwise" label:@"Tải lại" action:@selector(reloadPage)],
        [self button:@"globe" label:@"Mở trong thẻ Reynard" action:@selector(openTab)],
        [self button:@"minus" label:@"Thu gọn" action:@selector(collapse)],
        [self button:@"xmark" label:@"Đóng và giải phóng bộ nhớ" action:@selector(discard)]]];
    _bar.distribution=UIStackViewDistributionFillEqually; [_panel addSubview:_bar];
    _head=[self button:@"bubble.left.and.bubble.right.fill" label:@"Mở Arena.ai" action:@selector(openTab)];
    [_head setImage:nil forState:UIControlStateNormal];
    [_head setTitle:@"arena.ai" forState:UIControlStateNormal];
    _head.titleLabel.font=[UIFont boldSystemFontOfSize:12];_head.titleLabel.adjustsFontSizeToFitWidth=YES;
    [_head addGestureRecognizer:[[UILongPressGestureRecognizer alloc] initWithTarget:self action:@selector(quick:)]];
    _head.bounds=CGRectMake(0,0,52,52); _head.layer.cornerRadius=26;
    _head.backgroundColor=[UIColor colorWithRed:0.87 green:0.12 blue:0.2 alpha:1];
    _head.layer.shadowOpacity=0.36; _head.layer.shadowRadius=6; _head.layer.shadowOffset=CGSizeMake(0,3);
    [_head addGestureRecognizer:[[UIPanGestureRecognizer alloc] initWithTarget:self action:@selector(pan:)]];
    _wall=[[UIImageView alloc] initWithFrame:_head.bounds]; _wall.clipsToBounds=YES; _wall.contentMode=UIViewContentModeScaleAspectFill;
    NSData *pic=[NSUserDefaults.standardUserDefaults dataForKey:@"ABImage"];if(pic)_wall.image=[UIImage imageWithData:pic];
    [_head addSubview:_wall];
    _badge=[UIView new];_badge.backgroundColor=UIColor.systemGreenColor;_badge.layer.cornerRadius=6.5;_badge.userInteractionEnabled=NO;_badge.hidden=YES;[_head addSubview:_badge];
    [self addSubview:_head]; [self styleBubble];
    NSNotificationCenter *nc=NSNotificationCenter.defaultCenter;
    [nc addObserver:self selector:@selector(keyboardChanged:) name:UIKeyboardWillChangeFrameNotification object:nil];
    [nc addObserver:self selector:@selector(keyboardChanged:) name:UIKeyboardWillHideNotification object:nil];
    [nc addObserver:self selector:@selector(pressure:) name:UIApplicationDidReceiveMemoryWarningNotification object:nil];
    [nc addObserver:self selector:@selector(background:) name:UIApplicationDidEnterBackgroundNotification object:nil];
    [nc addObserver:self selector:@selector(foreground:) name:UIApplicationDidBecomeActiveNotification object:nil];
    return self;
}
- (void)keyboardChanged:(NSNotification *)note {
    _keyboard=[note.name isEqual:UIKeyboardWillHideNotification] ? CGRectZero : [note.userInfo[UIKeyboardFrameEndUserInfoKey] CGRectValue];
    [self setNeedsLayout];
}
- (CGRect)room {
    CGRect r=CGRectInset(UIEdgeInsetsInsetRect(self.bounds,self.safeAreaInsets),8,8);
    if (!CGRectIsEmpty(_keyboard) && self.window) {
        CGRect k=[self convertRect:_keyboard fromCoordinateSpace:self.window.screen.coordinateSpace];
        if (CGRectIntersectsRect(k,r) && CGRectGetMaxY(k)>=CGRectGetMaxY(r))
            r.size.height=MAX(_head.bounds.size.height,CGRectGetMinY(k)-CGRectGetMinY(r)-6);
    }
    return r;
}
- (void)layoutSubviews {
    [super layoutSubviews]; CGRect r=self.room;
    CGFloat radius=_head.bounds.size.width/2;
    if (!_dragging) _head.center=CGPointMake(_left?CGRectGetMinX(r)+radius:CGRectGetMaxX(r)-radius,CGRectGetMinY(r)+radius+_fraction*MAX(0,r.size.height-2*radius));
    if (_panel.hidden) return;
    CGFloat scale=[NSUserDefaults.standardUserDefaults floatForKey:@"ABScale"];
    CGFloat w=MIN(r.size.width,MAX(310,MIN(410,r.size.width)*scale)),h=MIN(620,r.size.height)*scale;
    _panel.frame=CGRectMake(_left?CGRectGetMinX(r):CGRectGetMaxX(r)-w,MAX(CGRectGetMinY(r),MIN(CGRectGetMaxY(r)-h,_head.center.y-h/2)),w,h);
    _title.frame=CGRectMake(14,0,MAX(0,w-236),44); _bar.frame=CGRectMake(w-220,0,220,44);
    _web.frame=CGRectMake(0,44,w,MAX(0,h-44));
}
- (void)pan:(UIPanGestureRecognizer *)g {
    if (g.state==UIGestureRecognizerStateBegan) { _dragging=YES; _start=_head.center; }
    CGPoint t=[g translationInView:self]; CGFloat radius=_head.bounds.size.width/2;
    CGRect r=CGRectInset(self.room,radius,radius);
    CGFloat speed=[NSUserDefaults.standardUserDefaults floatForKey:@"ABSpeed"]; t.x*=speed;t.y*=speed;
    _head.center=CGPointMake(MAX(CGRectGetMinX(r),MIN(CGRectGetMaxX(r),_start.x+t.x)),MAX(CGRectGetMinY(r),MIN(CGRectGetMaxY(r),_start.y+t.y)));
    if(g.state==UIGestureRecognizerStateEnded || g.state==UIGestureRecognizerStateCancelled){
        _dragging=NO; _left=_head.center.x<CGRectGetMidX(r);
        _fraction=(_head.center.y-CGRectGetMinY(r))/MAX(1,r.size.height);
        [NSUserDefaults.standardUserDefaults setObject:@{@"left":@(_left),@"y":@(_fraction)} forKey:ABPosition];
        [self setNeedsLayout]; [UIView animateWithDuration:0.2 animations:^{[self layoutIfNeeded];}];
    }
}
- (void)expand {
    [self checkIdle]; _badge.hidden=YES; [self.window endEditing:YES]; _head.hidden=YES; _panel.hidden=NO;
    if (!_web) {
        WKWebViewConfiguration *cfg=[WKWebViewConfiguration new];
        LVCBridge *bridge=[LVCBridge new];bridge.owner=self;
        WKContentWorld *world=[WKContentWorld worldWithName:@"LVCStatus"];
        [cfg.userContentController addScriptMessageHandler:bridge contentWorld:world name:@"lvcStatus"];
        [cfg.userContentController addUserScript:[[WKUserScript alloc] initWithSource:AB_SCRIPT injectionTime:WKUserScriptInjectionTimeAtDocumentEnd forMainFrameOnly:YES inContentWorld:world]];
        _web=[[WKWebView alloc] initWithFrame:CGRectZero configuration:cfg];
        _web.navigationDelegate=self; _web.allowsBackForwardNavigationGestures=YES;
        [_panel addSubview:_web]; [self reloadPage];
    }
    [self active];[self setNeedsLayout];
}
- (void)reloadPage {
    _pending=NO;[self endTask];_title.text=@"Đang tải…";
    if (ABArena(_web.URL)) [_web reload];
    else [_web loadRequest:[NSURLRequest requestWithURL:(_lastPage ?: [NSURL URLWithString:ABHome])]];
}
- (void)collapse { [_web endEditing:YES]; _panel.hidden=YES; _head.hidden=NO; }
- (void)discard {
    if(ABArena(_web.URL))_lastPage=_web.URL;
    [_idle invalidate];_idle=nil;_pending=NO;[self endTask];[self collapse]; _web.navigationDelegate=nil; [_web stopLoading]; [_web removeFromSuperview]; _web=nil; }
- (void)pressure:(NSNotification *)n { if(_web && _panel.hidden){[self note:@"Thiếu RAM, giải phóng trang"];[self discard];} }
- (void)openTab {
    NSURLComponents *c=[NSURLComponents componentsWithString:@"reynard://open"];
    c.queryItems=@[[NSURLQueryItem queryItemWithName:@"url" value:ABArena(_web.URL)?_web.URL.absoluteString:ABHome]];
    [UIApplication.sharedApplication openURL:c.URL options:@{} completionHandler:^(BOOL ok){
        if(ok) [self collapse]; else { [self note:@"Reynard từ chối liên kết"]; UIAlertController *a=[UIAlertController alertControllerWithTitle:@"Mở trong Reynard" message:@"Dán https://arena.ai/ vào thanh địa chỉ Reynard." preferredStyle:UIAlertControllerStyleAlert];[a addAction:[UIAlertAction actionWithTitle:@"Sao chép" style:UIAlertActionStyleDefault handler:^(UIAlertAction *v){UIPasteboard.generalPasteboard.string=ABHome;}]];[a addAction:[UIAlertAction actionWithTitle:@"Đóng" style:UIAlertActionStyleCancel handler:nil]];[self show:a]; }
    }];
}
- (void)webView:(WKWebView *)web decidePolicyForNavigationAction:(WKNavigationAction *)a decisionHandler:(void (^)(WKNavigationActionPolicy))reply {
    BOOL top=!a.targetFrame || a.targetFrame.mainFrame;
    if(top && !ABArena(a.request.URL)){_title.text=@"Dùng Reynard ↗"; reply(WKNavigationActionPolicyCancel); return;}
    if(!a.targetFrame){reply(WKNavigationActionPolicyCancel);[web loadRequest:a.request];return;}
    reply(WKNavigationActionPolicyAllow);
}
- (void)webView:(WKWebView *)web didFinishNavigation:(WKNavigation *)nav { _title.text=@"arena.ai"; }
- (void)webView:(WKWebView *)web didFailProvisionalNavigation:(WKNavigation *)nav withError:(NSError *)err {if(err.code!=NSURLErrorCancelled){_title.text=@"Lỗi tải trang";[self note:[NSString stringWithFormat:@"Lỗi tải %ld",(long)err.code]];}}
- (void)webViewWebContentProcessDidTerminate:(WKWebView *)web { _title.text=@"Cần tải lại";[self note:@"WebKit đã dừng"];_pending=NO;[self endTask]; }
@end

static void ABShow(UIWindow *window){
    if(!window.isKeyWindow || window.windowLevel!=UIWindowLevelNormal || !window.rootViewController) return;
    for(UIView *v in window.subviews) if([v isKindOfClass:LVCBubble.class]){[window bringSubviewToFront:v];return;}
    [window addSubview:[[LVCBubble alloc] initWithFrame:window.bounds]];
}
__attribute__((constructor)) static void ABInit(void){
    dispatch_async(dispatch_get_main_queue(), ^{
        if(![NSBundle.mainBundle.executableURL.lastPathComponent isEqualToString:@"Reynard"])return;
        NSNotificationCenter *nc=NSNotificationCenter.defaultCenter;
        [nc addObserverForName:UIWindowDidBecomeKeyNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *n){ABShow(n.object);}];
        void (^refresh)(NSNotification *)=^(NSNotification *n){
            for(UIScene *s in UIApplication.sharedApplication.connectedScenes)
                if([s isKindOfClass:UIWindowScene.class]) ABShow(((UIWindowScene *)s).keyWindow);
        };
        [nc addObserverForName:UIApplicationDidBecomeActiveNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:refresh];
        refresh(nil);
    });
}
