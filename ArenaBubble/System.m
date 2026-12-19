#import <UIKit/UIKit.h>
#import <notify.h>
#define Toggle "vn.lvc38.arena.toggle"
#define State "vn.lvc38.arena.state"
#ifdef MODULE
@protocol CCUIContentModule <NSObject>
- (UIViewController *)contentViewController;
@end
@interface LVCArenaControl : UIViewController <CCUIContentModule>
@end
@implementation LVCArenaControl
- (UIViewController *)contentViewController {return self;}
- (UIViewController *)backgroundViewController {return nil;}
- (BOOL)providesOwnPlatter{return NO;}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIButton *b=[UIButton buttonWithType:UIButtonTypeCustom];b.frame=self.view.bounds;b.autoresizingMask=18;
    [b setTitle:@"arena.ai" forState:0];b.titleLabel.font=[UIFont boldSystemFontOfSize:13];
    [b addAction:[UIAction actionWithHandler:^(UIAction *a){notify_post(Toggle);}] forControlEvents:UIControlEventTouchUpInside];[self.view addSubview:b];
}
@end
#else
@interface LVCArenaWindow:UIWindow
@end
@implementation LVCArenaWindow
- (void)sendEvent:(UIEvent *)event {
    if(event.allTouches.anyObject.phase==UITouchPhaseBegan && [self.rootViewController respondsToSelector:NSSelectorFromString(@"touchPanel")]) [self.rootViewController performSelector:@selector(touchPanel)];
    [super sendEvent:event];
}
- (UIView *)hitTest:(CGPoint)p withEvent:(UIEvent *)e {
    UIView *v=[super hitTest:p withEvent:e];return v==self||v==self.rootViewController.view?nil:v;
}
@end
static LVCArenaWindow *overlay;
static UIButton *head;
@interface LVCArenaHost:UIViewController
@property(nonatomic,strong) UIView *panel,*host,*grip,*bar;
@property(nonatomic,strong) UILabel *status;
@property(nonatomic,strong) id manager, presenter;
@property(nonatomic,strong) NSTimer *idle;
@end
@interface NSObject (LVCHostAPI)
+ (id)sharedInstance;
- (id)scenes;
- (id)sceneWithIdentifier:(NSString *)identifier;
- (void)enumerateScenesWithBlock:(void (^)(id))block;
- (id)uiPresentationManager;
- (id)createPresenterWithIdentifier:(NSString *)identifier;
- (id)allScenes;
- (id)applicationWithBundleIdentifier:(NSString *)bid;
- (id)mainScene;
- (id)createScenePresenterWithIdentity:(NSString *)name;
- (void)activate;
- (UIView *)presentationView;
- (id)clientProcess;
- (NSString *)bundleIdentifier;
- (id)contextHostManager;
- (void)enableHostingForRequester:(NSString *)name orderFront:(BOOL)front;
- (UIView *)hostViewForRequester:(NSString *)name enableAndOrderFront:(BOOL)front;
- (void)disableHostingForRequester:(NSString *)name;
- (BOOL)isUILocked;
@end
static NSString *const requester=@"vn.lvc38.arenasystem";
@implementation LVCArenaHost
- (void)closePanel {
    [_idle invalidate];_idle=nil;
    [_host removeFromSuperview];_host=nil;
    @try { [_manager disableHostingForRequester:requester]; } @catch(NSException *e){ NSLog(@"Arena: release %@",e.name); }
    @try { [_presenter invalidate]; } @catch(NSException *e){ NSLog(@"Arena presenter: %@",e.name); }
    _presenter=nil;
    _manager=nil;[_panel removeFromSuperview];_panel=nil;_bar=nil;_grip=nil;_status=nil;head.hidden=NO;
}
- (void)touchPanel {
    [_idle invalidate];__weak typeof(self) weak=self;
    _idle=[NSTimer scheduledTimerWithTimeInterval:300 repeats:NO block:^(NSTimer *t){[weak closePanel];}];
}
- (void)fit:(CGRect)f {
    CGRect r=UIEdgeInsetsInsetRect(self.view.bounds,self.view.safeAreaInsets);
    f.size.width=MIN(r.size.width,MAX(210,f.size.width));f.size.height=MIN(r.size.height,MAX(240,f.size.height));
    f.origin.x=MAX(r.origin.x,MIN(f.origin.x,CGRectGetMaxX(r)-f.size.width));f.origin.y=MAX(r.origin.y,MIN(f.origin.y,CGRectGetMaxY(r)-f.size.height));
    if(!_host){f.size.height=100;f.size.width=MIN(290,r.size.width);_grip.hidden=YES;}
    _panel.frame=f;_bar.frame=CGRectMake(0,0,f.size.width,40);_grip.frame=CGRectMake(f.size.width-44,f.size.height-44,44,44);
    _status.frame=CGRectMake(16,40,f.size.width-32,48);
    CGSize s=UIScreen.mainScreen.bounds.size;
    CGFloat scale=MIN(f.size.width/s.width,(f.size.height-40)/s.height);
    _host.bounds=(CGRect){CGPointZero,s};_host.transform=CGAffineTransformMakeScale(scale,scale);_host.center=CGPointMake(f.size.width/2,20+f.size.height/2);
}
- (void)movePanel:(UIPanGestureRecognizer *)g {
    CGPoint d=[g translationInView:self.view];[g setTranslation:CGPointZero inView:self.view];CGRect f=_panel.frame;
    if(g.view==_grip){f.size.width+=d.x;f.size.height+=d.y;}else f=CGRectOffset(f,d.x,d.y);
    [self fit:f];[self touchPanel];
    if(_host&&g.state==UIGestureRecognizerStateEnded)[NSUserDefaults.standardUserDefaults setObject:NSStringFromCGRect(_panel.frame) forKey:@"LVCPane8"];
}
- (void)openPanel {
    if(_panel)return;
    head.hidden=YES;_panel=[UIView new];_panel.backgroundColor=UIColor.clearColor;_panel.layer.cornerRadius=22;_panel.clipsToBounds=YES;[self.view addSubview:_panel];
    UIVisualEffectView *glass=[[UIVisualEffectView alloc]initWithEffect:[UIBlurEffect effectWithStyle:UIBlurEffectStyleSystemThickMaterial]];
    glass.frame=_panel.bounds;glass.autoresizingMask=UIViewAutoresizingFlexibleWidth|UIViewAutoresizingFlexibleHeight;glass.userInteractionEnabled=NO;[_panel addSubview:glass];
    _panel.tintColor=UIColor.labelColor;
    _status=[UILabel new];_status.font=[UIFont systemFontOfSize:14 weight:UIFontWeightMedium];_status.numberOfLines=0;_status.textColor=UIColor.secondaryLabelColor;_status.textAlignment=NSTextAlignmentCenter;_status.text=@"A01 · Không tìm thấy cửa sổ Reynard.";[_panel addSubview:_status];
    UIButton *minus=[UIButton buttonWithType:UIButtonTypeSystem];[minus setImage:[UIImage systemImageNamed:@"minus"] forState:0];[minus addTarget:self action:@selector(closePanel) forControlEvents:UIControlEventTouchUpInside];
    _panel.layer.cornerCurve=kCACornerCurveContinuous;_panel.layer.borderColor=[UIColor colorWithWhite:1 alpha:.18].CGColor;_panel.layer.borderWidth=.5;
    UIButton *retry=[UIButton buttonWithType:UIButtonTypeSystem];[retry setImage:[UIImage systemImageNamed:@"arrow.clockwise"] forState:0];
    __weak typeof(self) weak=self;
    [retry addAction:[UIAction actionWithHandler:^(UIAction *a){[weak closePanel];[weak openPanel];}] forControlEvents:UIControlEventTouchUpInside];
    [retry.widthAnchor constraintEqualToConstant:44].active=YES;
    UILabel *title=[UILabel new];title.font=[UIFont systemFontOfSize:15 weight:UIFontWeightSemibold];title.text=@"    Arena  ·  Reynard";title.textColor=UIColor.labelColor;
    _bar=[[UIStackView alloc]initWithArrangedSubviews:@[title,retry,minus]];[_panel addSubview:_bar];[minus.widthAnchor constraintEqualToConstant:48].active=YES;
    _grip=[[UIImageView alloc]initWithImage:[UIImage systemImageNamed:@"arrow.down.right" withConfiguration:[UIImageSymbolConfiguration configurationWithPointSize:12 weight:UIImageSymbolWeightBold]]];_grip.contentMode=UIViewContentModeCenter;_grip.userInteractionEnabled=YES;_grip.backgroundColor=UIColor.clearColor;_grip.tintColor=UIColor.secondaryLabelColor;_grip.layer.cornerRadius=22;[_panel addSubview:_grip];
    for(UIView *v in @[_bar,_grip])[v addGestureRecognizer:[[UIPanGestureRecognizer alloc]initWithTarget:self action:@selector(movePanel:)]];
    [self touchPanel];
    @try {
        Class c=NSClassFromString(@"FBSceneManager");id m=[c respondsToSelector:@selector(sharedInstance)]?[c sharedInstance]:nil;
        id scenes=[m respondsToSelector:@selector(scenes)]?[m scenes]:nil;
        if([scenes isKindOfClass:NSDictionary.class])scenes=[scenes allValues];
        if(!scenes && [m respondsToSelector:@selector(allScenes)])scenes=[m allScenes];
        if([scenes isKindOfClass:NSDictionary.class])scenes=[scenes allValues];
        Class ac=NSClassFromString(@"SBApplicationController");
        id controller=[ac respondsToSelector:@selector(sharedInstance)]?[ac sharedInstance]:nil;
        id app=[controller respondsToSelector:@selector(applicationWithBundleIdentifier:)]?[controller applicationWithBundleIdentifier:@"com.minh-ton.Reynard"]:nil;
        id primary=[app respondsToSelector:@selector(mainScene)]?[app mainScene]:nil;
        NSMutableOrderedSet *matches=[NSMutableOrderedSet orderedSet];
        NSString *bid=@"com.minh-ton.Reynard";
        NSString *prefix=[NSString stringWithFormat:@"sceneID:%@-",bid];
        if(primary)[matches addObject:primary];
        if([m respondsToSelector:@selector(sceneWithIdentifier:)]){
            id direct=[m sceneWithIdentifier:[prefix stringByAppendingString:@"default"]];
            if(direct)[matches addObject:direct];
        }
        void (^consider)(id)=^(id candidate){
            id process=[candidate respondsToSelector:@selector(clientProcess)]?[candidate clientProcess]:nil;
            NSString *identifier=[candidate respondsToSelector:@selector(identifier)]?[candidate identifier]:nil;
            if(([process respondsToSelector:@selector(bundleIdentifier)]&&[[process bundleIdentifier] isEqual:bid])||([identifier isKindOfClass:NSString.class]&&[identifier hasPrefix:prefix]))[matches addObject:candidate];
        };
        for(id candidate in scenes)consider(candidate);
        if([m respondsToSelector:@selector(enumerateScenesWithBlock:)])[m enumerateScenesWithBlock:consider];
        if(!matches.count)_status.text=!m?@"S01 · FrontBoard không khả dụng":!app?@"S02 · Không nhận diện được Reynard":@"S03 · Chưa ghép được cửa sổ Reynard";
        for(id scene in matches){
            _status.text=@"S04 · Đã thấy Reynard, chưa gắn được màn hình";
            id pm=[scene respondsToSelector:@selector(uiPresentationManager)]?[scene uiPresentationManager]:nil;
            if([pm respondsToSelector:@selector(createPresenterWithIdentifier:)])_presenter=[pm createPresenterWithIdentifier:requester];
            if(!_presenter&&[scene respondsToSelector:@selector(createScenePresenterWithIdentity:)])_presenter=[scene createScenePresenterWithIdentity:requester];
            if(_presenter){
                if([_presenter respondsToSelector:@selector(activate)]&&[_presenter respondsToSelector:@selector(presentationView)]){
                    [_presenter activate];UIView *content=[_presenter presentationView];
                    if([content isKindOfClass:UIView.class]){_host=content;[_panel insertSubview:content belowSubview:_bar];_status.hidden=YES;break;}
                }
                if([_presenter respondsToSelector:@selector(invalidate)])[_presenter invalidate];_presenter=nil;
            }
            id h=[scene respondsToSelector:@selector(contextHostManager)]?[scene contextHostManager]:nil;
            if(![h respondsToSelector:@selector(hostViewForRequester:enableAndOrderFront:)]||![h respondsToSelector:@selector(disableHostingForRequester:)])continue;
            _manager=h;if([h respondsToSelector:@selector(enableHostingForRequester:orderFront:)])[h enableHostingForRequester:requester orderFront:YES];UIView *v=[h hostViewForRequester:requester enableAndOrderFront:YES];
            if([v isKindOfClass:UIView.class]){_host=v;[_panel insertSubview:v belowSubview:_bar];_status.hidden=YES;}break;
        }
    } @catch(NSException *e){_status.text=[NSString stringWithFormat:@"Reynard: %@",e.name];}
    NSString *saved=[NSUserDefaults.standardUserDefaults stringForKey:@"LVCPane8"];
    CGRect target=saved?CGRectFromString(saved):CGRectMake(18,95,320,675);
    if(!_host)target=CGRectMake(head.center.x>self.view.bounds.size.width/2?self.view.bounds.size.width-302:12,head.center.y-50,290,100);
    [self fit:target];
    _panel.alpha=0;_panel.transform=CGAffineTransformMakeScale(.92,.92);
    [UIView animateWithDuration:.2 animations:^{self.panel.alpha=1;self.panel.transform=CGAffineTransformIdentity;}];
}

- (void)drag:(UIPanGestureRecognizer *)g {
    CGPoint t=[g translationInView:self.view];[g setTranslation:CGPointZero inView:self.view];
    CGRect r=UIEdgeInsetsInsetRect(self.view.bounds,self.view.safeAreaInsets);CGFloat d=head.bounds.size.width/2;
    head.center=CGPointMake(MAX(d,MIN(r.size.width-d,head.center.x+t.x)),MAX(CGRectGetMinY(r)+d,MIN(CGRectGetMaxY(r)-d,head.center.y+t.y)));
}
- (void)hold:(UILongPressGestureRecognizer *)g {
    if(g.state!=UIGestureRecognizerStateBegan)return;
    UIView *old=[self.view viewWithTag:381];if(old){[old removeFromSuperview];return;}
    UIStackView *box=[UIStackView new];box.axis=UILayoutConstraintAxisVertical;box.tag=381;box.backgroundColor=[UIColor colorWithWhite:0.1 alpha:0.94];box.layer.cornerRadius=16;
    box.frame=CGRectMake((self.view.bounds.size.width-260)/2,head.center.y>210?head.center.y-162:head.center.y+50,260,108);
    for(int i=0;i<2;i++){
        UISlider *s=[UISlider new];s.minimumValue=i?0.2:44;s.maximumValue=i?1:88;s.value=i?head.alpha:head.bounds.size.width;
        s.minimumValueImage=[UIImage systemImageNamed:i?@"sun.min":@"circle"];s.maximumValueImage=[UIImage systemImageNamed:i?@"sun.max":@"circle.fill"];
        [s addAction:[UIAction actionWithHandler:^(UIAction *a){CGFloat v=[(UISlider *)a.sender value];if(i)head.alpha=v;else{head.bounds=CGRectMake(0,0,v,v);head.layer.cornerRadius=v/2;}[NSUserDefaults.standardUserDefaults setFloat:v forKey:i?@"LVCOpacity":@"LVCDiameter"];} ] forControlEvents:UIControlEventValueChanged];[box addArrangedSubview:s];
    }[self.view addSubview:box];
}
- (void)viewDidLoad {
    [super viewDidLoad];NSUserDefaults *p=NSUserDefaults.standardUserDefaults;CGFloat d=[p floatForKey:@"LVCDiameter"]?:56;
    head=[UIButton buttonWithType:UIButtonTypeCustom];head.frame=CGRectMake(self.view.bounds.size.width-d-8,150,d,d);head.alpha=[p floatForKey:@"LVCOpacity"]?:1;head.layer.cornerRadius=d/2;head.backgroundColor=UIColor.labelColor;head.tintColor=UIColor.systemBackgroundColor;
    head.layer.shadowOpacity=.22;head.layer.shadowRadius=8;head.layer.shadowOffset=CGSizeMake(0,3);
    head.accessibilityLabel=@"Arena.ai";[head setImage:[UIImage systemImageNamed:@"bubble.left.and.bubble.right.fill" withConfiguration:[UIImageSymbolConfiguration configurationWithPointSize:22]] forState:0];head.titleLabel.font=[UIFont boldSystemFontOfSize:12];head.titleLabel.adjustsFontSizeToFitWidth=YES;
    [head addGestureRecognizer:[[UIPanGestureRecognizer alloc]initWithTarget:self action:@selector(drag:)]];
    [head addGestureRecognizer:[[UILongPressGestureRecognizer alloc]initWithTarget:self action:@selector(hold:)]];
    [head addAction:[UIAction actionWithHandler:^(UIAction *a){
        [[overlay viewWithTag:381] removeFromSuperview];
        [(LVCArenaHost *)overlay.rootViewController openPanel];
    }] forControlEvents:UIControlEventTouchUpInside];[self.view addSubview:head];
}
@end
static void update(void){
    BOOL enabled=[NSUserDefaults.standardUserDefaults boolForKey:@"LVCArenaOn"];
    if(enabled&&!overlay)for(UIScene *scene in UIApplication.sharedApplication.connectedScenes)if([scene isKindOfClass:UIWindowScene.class] && ((UIWindowScene *)scene).screen==UIScreen.mainScreen){
        overlay=[[LVCArenaWindow alloc]initWithWindowScene:(UIWindowScene *)scene];overlay.windowLevel=UIWindowLevelAlert+1;overlay.rootViewController=[LVCArenaHost new];break;
    }
    if(enabled&&!overlay && UIApplication.sharedApplication.windows.count){
        overlay=[[LVCArenaWindow alloc]initWithFrame:UIScreen.mainScreen.bounds];overlay.windowLevel=UIWindowLevelAlert+1;overlay.rootViewController=[LVCArenaHost new];
    }
    Class c=NSClassFromString(@"SBLockScreenManager");id lock=[c respondsToSelector:@selector(sharedInstance)]?[c sharedInstance]:nil;
    BOOL locked=![lock respondsToSelector:@selector(isUILocked)]||[lock isUILocked];
    overlay.hidden=!enabled||locked;
    if(overlay.hidden)[(LVCArenaHost *)overlay.rootViewController closePanel];
}
__attribute__((constructor))static void setup(void){dispatch_async(dispatch_get_main_queue(),^{
    [NSUserDefaults.standardUserDefaults registerDefaults:@{@"LVCArenaOn":@YES}];
    int lockToken;notify_register_dispatch("com.apple.springboard.lockstate",&lockToken,dispatch_get_main_queue(),^(int t){update();});
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW,5*NSEC_PER_SEC),dispatch_get_main_queue(),^{update();});
    int token;notify_register_dispatch(Toggle,&token,dispatch_get_main_queue(),^(int t){NSUserDefaults *p=NSUserDefaults.standardUserDefaults;[p setBool:![p boolForKey:@"LVCArenaOn"] forKey:@"LVCArenaOn"];update();});
    [NSNotificationCenter.defaultCenter addObserverForName:UISceneDidActivateNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *n){update();}];update();
});}
#endif
