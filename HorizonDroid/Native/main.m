#import <UIKit/UIKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

@interface Home : UIViewController <UIDocumentPickerDelegate>
@property(nonatomic,strong) UIStackView *body;
@property(nonatomic,strong) UISegmentedControl *tabs;
@property(nonatomic,copy) NSString *folder;
@property(nonatomic,strong) UILabel *status;
@property(nonatomic,strong) NSArray *versions;
@end
@implementation Home
- (NSURL *)root {
    return [[[NSFileManager.defaultManager URLsForDirectory:NSDocumentDirectory inDomains:NSUserDomainMask] firstObject] URLByAppendingPathComponent:@"Native/.minecraft" isDirectory:YES];
}
- (UILabel *)line:(NSString *)text size:(CGFloat)n {
    UILabel *l=[UILabel new]; l.text=text; l.numberOfLines=0;
    l.font=[UIFont systemFontOfSize:n weight:n>20?UIFontWeightBold:UIFontWeightMedium];
    [self.body addArrangedSubview:l]; return l;
}
- (UIButton *)action:(NSString *)title run:(void (^)(void))block {
    UIButtonConfiguration *cfg=[UIButtonConfiguration filledButtonConfiguration];
    cfg.title=title; cfg.cornerStyle=UIButtonConfigurationCornerStyleCapsule;
    cfg.baseBackgroundColor=[UIColor colorWithRed:.55 green:.91 blue:.78 alpha:1]; cfg.baseForegroundColor=UIColor.blackColor;
    UIButton *b=[UIButton buttonWithConfiguration:cfg primaryAction:[UIAction actionWithTitle:title image:nil identifier:nil handler:^(UIAction *a){block();}]];
    [self.body addArrangedSubview:b]; return b;
}
- (void)viewDidLoad {
    [super viewDidLoad]; self.overrideUserInterfaceStyle=UIUserInterfaceStyleDark;
    self.view.backgroundColor=[UIColor colorWithRed:.055 green:.09 blue:.12 alpha:1];
    self.tabs=[[UISegmentedControl alloc]initWithItems:@[@"Trang chủ",@"Phiên bản",@"Kho mod",@"Cài đặt"]];
    self.tabs.selectedSegmentIndex=0; [self.tabs addTarget:self action:@selector(render) forControlEvents:UIControlEventValueChanged];
    UIScrollView *scroll=[UIScrollView new]; self.body=[UIStackView new]; self.body.axis=UILayoutConstraintAxisVertical; self.body.spacing=14;
    [self.view addSubview:self.tabs]; [self.view addSubview:scroll]; [scroll addSubview:self.body];
    for(UIView *v in @[self.tabs,scroll,self.body]) v.translatesAutoresizingMaskIntoConstraints=NO;
    UILayoutGuide *g=self.view.safeAreaLayoutGuide,*c=scroll.contentLayoutGuide;
    [NSLayoutConstraint activateConstraints:@[
        [self.tabs.topAnchor constraintEqualToAnchor:g.topAnchor constant:10], [self.tabs.leadingAnchor constraintEqualToAnchor:g.leadingAnchor constant:16], [self.tabs.trailingAnchor constraintEqualToAnchor:g.trailingAnchor constant:-16],
        [scroll.topAnchor constraintEqualToAnchor:self.tabs.bottomAnchor], [scroll.bottomAnchor constraintEqualToAnchor:g.bottomAnchor], [scroll.leadingAnchor constraintEqualToAnchor:g.leadingAnchor], [scroll.trailingAnchor constraintEqualToAnchor:g.trailingAnchor],
        [self.body.topAnchor constraintEqualToAnchor:c.topAnchor constant:22], [self.body.bottomAnchor constraintEqualToAnchor:c.bottomAnchor constant:-22], [self.body.leadingAnchor constraintEqualToAnchor:c.leadingAnchor constant:24], [self.body.trailingAnchor constraintEqualToAnchor:c.trailingAnchor constant:-24], [self.body.widthAnchor constraintEqualToAnchor:scroll.frameLayoutGuide.widthAnchor constant:-48]]];
    [self render];
}
- (void)render {
    for(UIView *v in self.body.arrangedSubviews) [v removeFromSuperview];
    ((UIScrollView *)self.body.superview).contentOffset=CGPointZero;
    __weak Home *w=self;
    NSUserDefaults *prefs=NSUserDefaults.standardUserDefaults;
    NSString *version=[prefs stringForKey:@"NativeVersion"] ?: @"26.3";
    [self line:@"DROIDDIRECT    /    NATIVE  01" size:13].textColor=UIColor.systemMintColor;
    switch(self.tabs.selectedSegmentIndex){
    case 0:
        [self line:@"Minecraft Java" size:32]; [self line:version size:22];
        [self action:@"Chọn phiên bản" run:^{w.tabs.selectedSegmentIndex=1; [w render];}];
        [self line:@"Chưa thể chơi • Chưa tích hợp JVM iOS và renderer. Chọn phiên bản chưa tải game." size:15]; break;
    case 1:
        [self line:@"Phiên bản chính thức" size:26];
        [self action:@"Đọc danh sách từ Mojang" run:^{[w loadVersions];}];
        self.status=[self line:version size:15];
        for(NSString *name in self.versions) [self action:name run:^{[prefs setObject:name forKey:@"NativeVersion"]; w.tabs.selectedSegmentIndex=0; [w render];}]; break;
    case 2:{
        [self line:@"Thư viện Java" size:26];
        NSArray *folders=@[@"mods",@"resourcepacks",@"shaderpacks"];
        for(NSString *f in folders) [self action:f run:^{w.folder=f; [w render];}];
        NSString *f=self.folder ?: @"mods";
        [self action:[@"Nhập vào " stringByAppendingString:f] run:^{[w pick];}];
        self.status=[self line:[@"Native/.minecraft/" stringByAppendingString:f] size:14];
        for(NSString *file in [NSFileManager.defaultManager contentsOfDirectoryAtPath:[[self root] URLByAppendingPathComponent:f].path error:nil]) [self line:file size:16]; break;}
    default:
        [self line:@"Giao diện" size:26];
        BOOL keep=[prefs boolForKey:@"NativeKeepAwake"];
        [self action:keep?@"Giữ màn hình sáng: Bật":@"Giữ màn hình sáng: Tắt" run:^{[prefs setBool:!keep forKey:@"NativeKeepAwake"]; [w render];}];
        [self line:[NSString stringWithFormat:@"RAM vật lý: %.1f GiB",NSProcessInfo.processInfo.physicalMemory/1073741824.0] size:16];
    }
    UIApplication.sharedApplication.idleTimerDisabled=[prefs boolForKey:@"NativeKeepAwake"];
}
- (void)loadVersions {
    self.status.text=@"Đang tải…";
    NSURL *url=[NSURL URLWithString:@"https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"];
    [[[NSURLSession sharedSession] dataTaskWithURL:url completionHandler:^(NSData *data,NSURLResponse *r,NSError *err){
        id doc=data?[NSJSONSerialization JSONObjectWithData:data options:0 error:nil]:nil;
        NSMutableArray *names=[NSMutableArray array];
        if([doc isKindOfClass:NSDictionary.class] && [doc[@"versions"] isKindOfClass:NSArray.class])
            for(NSDictionary *v in doc[@"versions"]) if([v isKindOfClass:NSDictionary.class] && [@"release" isEqual:v[@"type"]] && [v[@"id"] isKindOfClass:NSString.class]){
                [names addObject:v[@"id"]]; if(names.count==30) break;
            }
        dispatch_async(dispatch_get_main_queue(),^{
            if(names.count) self.versions=names;
            if(self.tabs.selectedSegmentIndex==1){[self render]; if(!names.count) self.status.text=err.localizedDescription ?: @"Không đọc được danh sách";}
        });
    }] resume];
}
- (void)pick {
    UIDocumentPickerViewController *p=[[UIDocumentPickerViewController alloc]initForOpeningContentTypes:@[UTTypeData] asCopy:YES]; p.delegate=self;
    [self presentViewController:p animated:YES completion:nil];
}
- (void)documentPicker:(UIDocumentPickerViewController *)controller didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {
    NSURL *src=urls.firstObject; NSString *f=self.folder ?: @"mods";
    NSString *ext=[f isEqual:@"mods"]?@"jar":@"zip";
    if(![src.pathExtension.lowercaseString isEqual:ext]){self.status.text=[@"Chỉ nhận ." stringByAppendingString:ext];return;}
    NSURL *dir=[[self root] URLByAppendingPathComponent:f]; NSError *e=nil;
    NSFileManager *fm=NSFileManager.defaultManager;
    if(![fm createDirectoryAtURL:dir withIntermediateDirectories:YES attributes:nil error:&e] || ![fm copyItemAtURL:src toURL:[dir URLByAppendingPathComponent:src.lastPathComponent] error:&e]) self.status.text=e.localizedDescription;
    else [self render];
}
@end
@interface App : UIResponder <UIApplicationDelegate>
@property(nonatomic,strong) UIWindow *window;
@end
@implementation App
- (BOOL)application:(UIApplication *)app didFinishLaunchingWithOptions:(NSDictionary *)opts {
    self.window=[[UIWindow alloc]initWithFrame:UIScreen.mainScreen.bounds]; self.window.rootViewController=[Home new]; [self.window makeKeyAndVisible]; return YES;
}
@end
int main(int argc,char **argv){@autoreleasepool{return UIApplicationMain(argc,argv,nil,NSStringFromClass(App.class));}}
