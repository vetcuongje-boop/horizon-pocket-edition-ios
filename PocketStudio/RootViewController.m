#import "RootViewController.h"
#import "StudioData.h"
#import <CommonCrypto/CommonDigest.h>
#import <QuartzCore/QuartzCore.h>
#import <compression.h>
#import <dispatch/dispatch.h>
#import <errno.h>
#import <fcntl.h>
#import <spawn.h>
#import <string.h>
#import <sys/wait.h>
#import <unistd.h>

@interface RootViewController () <NSURLSessionTaskDelegate, UITextViewDelegate, UITableViewDataSource,
                                  UISearchBarDelegate, UIDocumentPickerDelegate>
@property(nonatomic, strong) UILabel *previewLabel;
@property(nonatomic, strong) NSLayoutConstraint *previewHeight;
@property(nonatomic, weak) UIStackView *commandList;
@property(nonatomic, strong) CADisplayLink *link;
@property(nonatomic) double startTime;
@property(nonatomic) NSInteger frames;
@property(nonatomic) BOOL downloading;
@property(nonatomic, strong) NSURL *downloaded;
@property(nonatomic, strong) UIView *chat, *tools;
@property(nonatomic, strong) UITableView *history;
@property(nonatomic, strong) NSMutableArray *lines;
@property(nonatomic, strong) UILabel *hint;
@property(nonatomic, strong) NSLayoutConstraint *promptHeight;
@property(nonatomic, strong) UITextView *prompt;
@property(nonatomic, strong) UISegmentedControl *tabs;
@property(nonatomic, strong) UIButton *model, *send;
@property(nonatomic, copy) NSString *endpoint, *key, *engine;
@property(nonatomic, strong) NSMutableArray *messages;
@property(nonatomic, strong) NSMutableDictionary *skills;
@property(nonatomic) BOOL busy;

@property(nonatomic, strong) UITextView *editor, *console;
@property(nonatomic, strong) UIButton *buildButton, *shareButton;
@property(nonatomic, copy) NSString *work;
@end
@implementation RootViewController
- (NSString *)path:(NSString *)name {
  return [self.work stringByAppendingPathComponent:name];
}
- (UIButton *)button:(NSString *)text action:(SEL)action {
  UIButton *b = [UIButton buttonWithType:UIButtonTypeSystem];
  [b setTitle:text forState:UIControlStateNormal];
  [b addTarget:self action:action forControlEvents:UIControlEventTouchUpInside];
  return b;
}
- (void)viewDidLoad {
  [super viewDidLoad];
  self.title = [NSBundle.mainBundle.bundleIdentifier hasSuffix:@"horizonstudiolab"] ? @"Horizon Lab"
                                                                                    : @"Horizon Studio";
  self.overrideUserInterfaceStyle = UIUserInterfaceStyleDark;
  self.view.backgroundColor = [UIColor colorWithRed:0.051 green:0.051 blue:0.066 alpha:1];
  self.view.tintColor = [UIColor colorWithRed:.73 green:.69 blue:1 alpha:1];
  self.navigationController.navigationBar.tintColor = UIColor.labelColor;
  self.work = [NSHomeDirectory() stringByAppendingPathComponent:@"Documents/vn.starling.studio"];
  NSError *error = nil;
  [[NSFileManager defaultManager] createDirectoryAtPath:self.work
                            withIntermediateDirectories:YES
                                             attributes:nil
                                                  error:&error];
  self.editor = [UITextView new];
  self.console = [UITextView new];
  for (UITextView *v in @[ self.editor, self.console ]) {
    v.font = [UIFont monospacedSystemFontOfSize:13 weight:UIFontWeightRegular];
    v.backgroundColor = [UIColor colorWithRed:0.095 green:0.095 blue:0.12 alpha:1];
    v.textContainerInset = UIEdgeInsetsMake(12, 10, 12, 10);
    v.autocorrectionType = UITextAutocorrectionTypeNo;
    v.autocapitalizationType = UITextAutocapitalizationTypeNone;
    v.smartQuotesType = UITextSmartQuotesTypeNo;
    v.smartDashesType = UITextSmartDashesTypeNo;
    v.keyboardDismissMode = UIScrollViewKeyboardDismissModeInteractive;
  }
  self.editor.text = [NSString stringWithContentsOfFile:[self path:@"main.m"]
                                               encoding:NSUTF8StringEncoding
                                                  error:nil]
                         ?: StudioSample;
  self.console.editable = NO;
  self.console.textColor = UIColor.systemMintColor;
  self.console.text =
      error.localizedDescription ?: @"main.m  /  Objective-C  ·  arm64\nSửa code rồi bấm Build IPA.";
  self.buildButton = [self button:@"▶ Build IPA" action:@selector(buildIPA)];
  self.shareButton = [self button:@"Xuất IPA" action:@selector(shareIPA)];
  self.shareButton.enabled = NO;
  UIStackView *bar = [[UIStackView alloc] initWithArrangedSubviews:@[
    [self button:@"Lưu" action:@selector(saveCode)], [self button:@".m" action:@selector(exportCode)],
    self.buildButton, self.shareButton, [self button:@"Ẩn phím" action:@selector(hideKeys)]
  ]];
  bar.distribution = UIStackViewDistributionEqualSpacing;
  self.tools = bar;
  self.editor.delegate = self;
  self.editor.layer.cornerRadius = 14;
  self.console.layer.cornerRadius = 14;
  self.editor.textColor = UIColor.labelColor;
  self.tabs = [[UISegmentedControl alloc] initWithItems:@[ @"Chat", @"main.m", @"Build" ]];
  self.tabs.selectedSegmentTintColor = [UIColor colorWithRed:.24 green:.22 blue:.35 alpha:1];
  [self.tabs setTitleTextAttributes:@{NSForegroundColorAttributeName : UIColor.secondaryLabelColor}
                           forState:UIControlStateNormal];
  [self.tabs setTitleTextAttributes:@{NSForegroundColorAttributeName : UIColor.whiteColor}
                           forState:UIControlStateSelected];
  [self.tabs addTarget:self action:@selector(switchTab) forControlEvents:UIControlEventValueChanged];
  self.tabs.selectedSegmentIndex = 0;
  self.navigationItem.leftBarButtonItem =
      [[UIBarButtonItem alloc] initWithImage:[UIImage systemImageNamed:@"plus.bubble"]
                                       style:0
                                      target:self
                                      action:@selector(clearChat)];
  self.navigationItem.rightBarButtonItem =
      [[UIBarButtonItem alloc] initWithImage:[UIImage systemImageNamed:@"puzzlepiece.extension"]
                                       style:0
                                      target:self
                                      action:@selector(guide)];
  UIBarButtonItem *folder = [[UIBarButtonItem alloc] initWithImage:[UIImage systemImageNamed:@"folder"] style:0 target:self action:@selector(projects)];
  self.navigationItem.leftBarButtonItems = @[folder, self.navigationItem.leftBarButtonItem];
  self.chat = [self makeChat];
  // Pin the chrome independently. Hidden pages retain their geometry during transitions.
  UILayoutGuide *g = self.view.safeAreaLayoutGuide;
  for (UIView *v in @[ self.tabs, self.chat, bar, self.editor, self.console ]) {
    v.translatesAutoresizingMaskIntoConstraints = NO;
    [self.view addSubview:v];
    [NSLayoutConstraint activateConstraints:@[
      [v.leadingAnchor constraintEqualToAnchor:g.leadingAnchor constant:12],
      [v.trailingAnchor constraintEqualToAnchor:g.trailingAnchor constant:-12]
    ]];
  }
  [NSLayoutConstraint activateConstraints:@[
    [self.tabs.topAnchor constraintEqualToAnchor:g.topAnchor],
    [self.tabs.heightAnchor constraintEqualToConstant:34],
    [bar.topAnchor constraintEqualToAnchor:self.tabs.bottomAnchor constant:4],
    [bar.heightAnchor constraintEqualToConstant:44]
  ]];
  for (UIView *page in @[ self.chat, self.console ]) {
    NSLayoutYAxisAnchor *top = page == self.chat ? self.tabs.bottomAnchor : bar.bottomAnchor;
    NSLayoutConstraint *bottom =
        [page.bottomAnchor constraintEqualToAnchor:self.view.keyboardLayoutGuide.topAnchor constant:-4];
    bottom.priority = 999;
    [NSLayoutConstraint activateConstraints:@[
      [page.topAnchor constraintEqualToAnchor:top constant:8], bottom,
      [page.bottomAnchor constraintLessThanOrEqualToAnchor:g.bottomAnchor constant:-4]
    ]];
  }
  self.previewLabel = [UILabel new];
  self.previewLabel.textAlignment = NSTextAlignmentCenter;
  self.previewLabel.numberOfLines = 3;
  self.previewLabel.layer.cornerRadius = 14;
  self.previewLabel.clipsToBounds = YES;
  self.previewLabel.hidden = YES;
  self.previewLabel.translatesAutoresizingMaskIntoConstraints = NO;
  [self.view addSubview:self.previewLabel];
  self.previewHeight = [self.previewLabel.heightAnchor constraintEqualToConstant:0];
  [NSLayoutConstraint activateConstraints:@[self.previewHeight,
    [self.previewLabel.leadingAnchor constraintEqualToAnchor:self.editor.leadingAnchor],
    [self.previewLabel.trailingAnchor constraintEqualToAnchor:self.editor.trailingAnchor],
    [self.previewLabel.topAnchor constraintEqualToAnchor:bar.bottomAnchor constant:4]]];
  NSLayoutConstraint *keyboard = [self.editor.bottomAnchor constraintEqualToAnchor:self.view.keyboardLayoutGuide.topAnchor constant:-4];
  keyboard.priority = 999;
  [NSLayoutConstraint activateConstraints:@[keyboard,
    [self.editor.bottomAnchor constraintLessThanOrEqualToAnchor:g.bottomAnchor constant:-4],
    [self.editor.topAnchor constraintEqualToAnchor:self.previewLabel.bottomAnchor constant:6]]];
  bar.hidden = YES;
  self.editor.hidden = YES;
  self.console.hidden = YES;
}
- (void)projects {
  [self hideKeys];
  if (!self.buildButton.enabled || ![self writeSource]) {
    [self notice:@"Chờ build xong và kiểm tra main.m đã lưu."];
    return;
  }
  NSString *base = [NSHomeDirectory() stringByAppendingPathComponent:@"Documents/vn.starling.studio"];
  NSString *root = [base stringByAppendingPathComponent:@"Projects"];
  NSFileManager *fm = NSFileManager.defaultManager;
  UIAlertController *a = [UIAlertController alertControllerWithTitle:@"Workspace"
      message:@"Mỗi dự án có main.m riêng. App mẫu dùng chung ID PocketDemo."
      preferredStyle:UIAlertControllerStyleActionSheet];
  void (^open)(NSString *, NSString *) = ^(NSString *dir, NSString *title) {
    NSError *error = nil;
    NSString *code = [NSString stringWithContentsOfFile:[dir stringByAppendingPathComponent:@"main.m"]
                                            encoding:NSUTF8StringEncoding error:&error];
    if (!code) { [self notice:error.localizedDescription]; return; }
    self.work = dir;
    self.title = title;
    self.editor.text = code;
    [self.editor.undoManager removeAllActions];
    self.console.text = @"main.m  ·  Objective-C / arm64";
    self.shareButton.enabled = NO;
    self.tabs.selectedSegmentIndex = 1;
    [self switchTab];
  };
  [a addAction:[UIAlertAction actionWithTitle:@"＋ Tạo app UIKit" style:0 handler:^(UIAlertAction *action) {
    UIAlertController *newApp = [UIAlertController alertControllerWithTitle:@"Dự án mới"
        message:@"Tên 1–32 ký tự · chữ, số, dấu cách, - hoặc _" preferredStyle:1];
    [newApp addTextFieldWithConfigurationHandler:^(UITextField *f) { f.placeholder = @"My App"; }];
    [newApp addAction:[UIAlertAction actionWithTitle:@"Tạo" style:0 handler:^(UIAlertAction *create) {
      NSString *name = [newApp.textFields.firstObject.text stringByTrimmingCharactersInSet:NSCharacterSet.whitespaceAndNewlineCharacterSet];
      NSMutableCharacterSet *allowed = [NSCharacterSet.alphanumericCharacterSet mutableCopy];
      [allowed addCharactersInString:@" -_"];
      if (!name.length || name.length > 32 || [name rangeOfCharacterFromSet:allowed.invertedSet].location != NSNotFound) {
        [self notice:@"Tên dự án không hợp lệ."]; return;
      }
      NSString *dir = [root stringByAppendingPathComponent:name];
      NSError *err = nil;
      if (![fm createDirectoryAtPath:root withIntermediateDirectories:YES attributes:nil error:&err] ||
          ![fm createDirectoryAtPath:dir withIntermediateDirectories:NO attributes:nil error:&err] ||
          ![StudioSample writeToFile:[dir stringByAppendingPathComponent:@"main.m"] atomically:YES encoding:NSUTF8StringEncoding error:&err]) {
        [self notice:err.localizedDescription]; return;
      }
      open(dir, name);
    }]];
    [self display:newApp];
  }]];
  [a addAction:[UIAlertAction actionWithTitle:@"Dự án gốc" style:0 handler:^(UIAlertAction *action) { open(base, @"Studio"); }]];
  for (NSString *name in [[fm contentsOfDirectoryAtPath:root error:nil] sortedArrayUsingSelector:@selector(localizedStandardCompare:)]) {
    NSString *dir = [root stringByAppendingPathComponent:name];
    if ([fm fileExistsAtPath:[dir stringByAppendingPathComponent:@"main.m"]])
      [a addAction:[UIAlertAction actionWithTitle:name style:0 handler:^(UIAlertAction *action) { open(dir, name); }]];
  }
  [self display:a];
}
- (void)preview {
  self.previewLabel.hidden = !self.previewLabel.hidden;
  self.previewHeight.constant = self.previewLabel.hidden ? 0 : 88;
  [self renderSample];
  [UIView animateWithDuration:.2 animations:^{ [self.view layoutIfNeeded]; }];
}
- (void)renderSample {
  if (self.previewLabel.hidden) return;
  NSString *code = self.editor.text;
  NSRegularExpression *re = [NSRegularExpression regularExpressionWithPattern:@"label\\.text\\s*=\\s*@\"([^\"\\n]*)\"" options:0 error:nil];
  NSTextCheckingResult *m = [re firstMatchInString:code options:0 range:NSMakeRange(0, code.length)];
  self.previewLabel.text = m ? [code substringWithRange:[m rangeAtIndex:1]] : @"Preview mẫu UIKit · cần label.text = @\"Hello\";";
  NSDictionary *colors = @{@"systemMintColor":UIColor.systemMintColor, @"systemBlueColor":UIColor.systemBlueColor,
      @"systemPurpleColor":UIColor.systemPurpleColor, @"whiteColor":UIColor.whiteColor, @"blackColor":UIColor.blackColor,
      @"systemOrangeColor":UIColor.systemOrangeColor, @"systemPinkColor":UIColor.systemPinkColor};
  self.previewLabel.backgroundColor = UIColor.systemBackgroundColor;
  self.previewLabel.textColor = UIColor.labelColor;
  for (NSString *name in colors) {
    if ([code containsString:[@"label.backgroundColor = UIColor." stringByAppendingString:name]]) self.previewLabel.backgroundColor = colors[name];
    if ([code containsString:[@"label.textColor = UIColor." stringByAppendingString:name]]) self.previewLabel.textColor = colors[name];
  }
}
- (void)hideKeys {
  [self.view endEditing:YES];
}
- (BOOL)writeSource {
  NSError *e = nil;
  BOOL ok = [self.editor.text writeToFile:[self path:@"main.m"]
                               atomically:YES
                                 encoding:NSUTF8StringEncoding
                                    error:&e];
  if (!ok || self.tabs.selectedSegmentIndex == 1)
    self.console.text = ok ? @"Đã lưu main.m" : e.localizedDescription;
  return ok;
}
- (void)saveCode {
  if (self.buildButton.enabled && [self writeSource])
    [self notice:@"Đã lưu main.m"];
}
- (void)buildIPA {
  if (!self.buildButton.enabled)
    return;
  self.tabs.selectedSegmentIndex = 2;
  [self switchTab];
  if (![self writeSource])
    return;
  self.editor.editable = NO;
  self.buildButton.enabled = NO;
  self.shareButton.enabled = NO;
  self.console.text = @"Đang biên dịch và liên kết…";
  dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
    NSString *log = [self path:@"build.log"];
    posix_spawn_file_actions_t a;
    int err = posix_spawn_file_actions_init(&a);
    BOOL initialized = err == 0;
    if (!err)
      err = posix_spawn_file_actions_addopen(&a, 1, log.fileSystemRepresentation,
                                             O_WRONLY | O_CREAT | O_TRUNC, 0600);
    if (!err)
      err = posix_spawn_file_actions_adddup2(&a, 1, 2);
    pid_t pid = 0;
    int status = 0;
    char *argv[] = {(char *)StudioPython.fileSystemRepresentation,
                    "-I",
                    "-c",
                    (char *)StudioBuilder.UTF8String,
                    (char *)self.work.fileSystemRepresentation,
                    (char *)StudioSDK.fileSystemRepresentation,
                    NULL};
    char *env[] = {"PATH=/usr/bin:/bin", NULL};
    if (!err)
      err = posix_spawn(&pid, argv[0], &a, NULL, argv, env);
    if (initialized)
      posix_spawn_file_actions_destroy(&a);
    if (!err)
      while (waitpid(pid, &status, 0) < 0) {
        if (errno != EINTR) {
          err = errno;
          break;
        }
      }
    NSString *message =
        err ? [NSString stringWithFormat:@"Không chạy được Python (%d): %s", err, strerror(err)]
            : [NSString stringWithContentsOfFile:log encoding:NSUTF8StringEncoding error:nil];
    BOOL ok = !err && WIFEXITED(status) && WEXITSTATUS(status) == 0 &&
              [[NSFileManager defaultManager] fileExistsAtPath:[self path:@"PocketDemo.ipa"]];
    dispatch_async(dispatch_get_main_queue(), ^{
      self.editor.editable = YES;
      self.buildButton.enabled = YES;
      self.shareButton.enabled = ok;
      if (err == EPERM) {
        self.console.text =
            @"Python bị từ chối (EPERM). Kho lệnh → Luros Bridge để build bản nháp bằng Terminal.";
        [self handoff];
        return;
      }
      self.console.text = message.length ? message : @"Không có log. Kiểm tra quyền chạy Python.";
    });
  });
}
- (void)exportCode {
  if (!self.buildButton.enabled || ![self writeSource])
    return;
  UIActivityViewController *sheet = [[UIActivityViewController alloc]
      initWithActivityItems:@[ [NSURL fileURLWithPath:[self path:@"main.m"]] ]
      applicationActivities:nil];
  sheet.popoverPresentationController.sourceView = self.editor;
  [self presentViewController:sheet animated:YES completion:nil];
}
- (void)shareIPA {
  UIActivityViewController *sheet = [[UIActivityViewController alloc]
      initWithActivityItems:@[ [NSURL fileURLWithPath:[self path:@"PocketDemo.ipa"]] ]
      applicationActivities:nil];
  sheet.popoverPresentationController.sourceView = self.shareButton;
  [self presentViewController:sheet animated:YES completion:nil];
}
- (void)textViewDidChange:(UITextView *)v {
  if (v == self.prompt) {
    [self resizeDraft];
    return;
  }
  self.shareButton.enabled = NO;
  [self renderSample];
}
- (void)resizeDraft {
  self.hint.hidden = self.prompt.text.length > 0;
  CGFloat width = self.prompt.bounds.size.width;
  CGFloat h = width > 0 ? [self.prompt sizeThatFits:CGSizeMake(width, CGFLOAT_MAX)].height : 38;
  self.promptHeight.constant = MIN(104, MAX(38, h));
}
- (void)switchTab {
  [self hideKeys];
  NSInteger i = self.tabs.selectedSegmentIndex;
  self.previewLabel.hidden = YES;
  self.previewHeight.constant = 0;
  [UIView transitionWithView:self.view
                    duration:.18
                     options:UIViewAnimationOptionTransitionCrossDissolve
                  animations:^{
                    self.tools.hidden = i == 0;
                    self.chat.hidden = i != 0;
                    self.editor.hidden = i != 1;
                    self.console.hidden = i != 2;
                    self.navigationItem.rightBarButtonItem.image =
                        [UIImage systemImageNamed:i == 2 ? @"cloud" : i == 1 ? @"eye" : @"puzzlepiece.extension"];
                    self.navigationItem.rightBarButtonItem.action =
                        i == 2 ? @selector(actions) : i == 1 ? @selector(preview) : @selector(guide);
                  }
                  completion:nil];
}
- (void)notice:(NSString *)msg {
  UIAlertController *a = [UIAlertController alertControllerWithTitle:@"Horizon Studio"
                                                             message:msg
                                                      preferredStyle:1];
  [a addAction:[UIAlertAction actionWithTitle:@"OK" style:0 handler:nil]];
  [self presentViewController:a animated:YES completion:nil];
}
- (UIView *)makeChat {
  self.skills = [NSMutableDictionary
      dictionaryWithDictionary:[NSUserDefaults.standardUserDefaults dictionaryForKey:@"skills"] ?: @{}];
  self.history = [[UITableView alloc] initWithFrame:CGRectZero style:UITableViewStylePlain];
  self.history.dataSource = self;
  self.history.separatorStyle = UITableViewCellSeparatorStyleNone;
  self.history.rowHeight = UITableViewAutomaticDimension;
  self.history.estimatedRowHeight = 84;
  self.history.allowsSelection = NO;
  self.history.backgroundView = [self welcome];
  self.history.backgroundColor = UIColor.clearColor;
  self.history.keyboardDismissMode = UIScrollViewKeyboardDismissModeInteractive;
  self.prompt = [UITextView new];
  self.prompt.backgroundColor = UIColor.clearColor;
  self.prompt.font = [UIFont systemFontOfSize:16];
  self.prompt.accessibilityLabel = @"Nhắn Horizon";
  NSLayoutConstraint *height = [self.prompt.heightAnchor constraintEqualToConstant:38];
  self.promptHeight = height;
  self.prompt.delegate = self;
  self.hint = [UILabel new];
  self.hint.text = @"Nhắn Horizon…";
  self.hint.font = self.prompt.font;
  self.hint.textColor = UIColor.secondaryLabelColor;
  self.hint.frame = CGRectMake(5, 8, 190, 20);
  [self.prompt addSubview:self.hint];
  height.priority = 999;
  height.active = YES;
  self.prompt.smartQuotesType = UITextSmartQuotesTypeNo;
  self.prompt.smartDashesType = UITextSmartDashesTypeNo;
  self.model = [self button:@"Local ▾" action:@selector(configure)];
  self.send = [self button:@"↑" action:@selector(submit)];
  self.send.titleLabel.font = [UIFont boldSystemFontOfSize:22];
  self.send.backgroundColor = self.view.tintColor;
  self.send.tintColor = UIColor.blackColor;
  self.send.layer.cornerRadius = 17;
  UIStackView *row = [[UIStackView alloc] initWithArrangedSubviews:@[
    [self button:@"＋ Menu" action:@selector(guide)], self.model,
    [self button:@"Kho lệnh" action:@selector(commands)], [UIView new],
    [self button:@"⌄" action:@selector(hideKeys)], self.send
  ]];
  row.spacing = 6;
  [row.heightAnchor constraintEqualToConstant:36].active = YES;
  UIStackView *box = [[UIStackView alloc] initWithArrangedSubviews:@[ self.prompt, row ]];
  box.axis = UILayoutConstraintAxisVertical;
  box.spacing = 6;
  box.layer.borderWidth = 1;
  box.layer.borderColor = [UIColor colorWithWhite:1 alpha:.12].CGColor;
  box.backgroundColor = [UIColor colorWithWhite:1 alpha:.085];
  box.layer.cornerRadius = 22;
  box.layoutMarginsRelativeArrangement = YES;
  box.layoutMargins = UIEdgeInsetsMake(7, 12, 10, 10);
  [self.send.widthAnchor constraintEqualToConstant:36].active = YES;
  UIStackView *page = [[UIStackView alloc] initWithArrangedSubviews:@[ self.history, box ]];
  page.axis = UILayoutConstraintAxisVertical;
  page.spacing = 8;
  [self clearChat];
  return page;
}
- (void)clearChat {
  if (self.busy)
    return;
  self.messages = [NSMutableArray new];
  self.prompt.text = @"";
  [self resizeDraft];
  self.lines = [NSMutableArray new];
  self.history.backgroundView.hidden = NO;
  [self.history reloadData];
  if (self.tabs.selectedSegmentIndex != 0) {
    self.tabs.selectedSegmentIndex = 0;
    [self switchTab];
  }
}
- (UIView *)welcome {
  UIView *bg = [UIView new];
  UIImageView *logo = [[UIImageView alloc] initWithImage:[UIImage imageNamed:@"Guide.jpg"]];
  logo.contentMode = UIViewContentModeScaleAspectFit;
  logo.clipsToBounds = YES;
  [logo.widthAnchor constraintEqualToConstant:170].active = YES;
  [logo.heightAnchor constraintEqualToConstant:92].active = YES;
  UILabel *title = [UILabel new];
  title.text = @"Hôm nay mình làm gì?";
  title.font = [UIFont boldSystemFontOfSize:24];
  UIStackView *items = [[UIStackView alloc] initWithArrangedSubviews:@[ logo, title ]];
  items.axis = UILayoutConstraintAxisVertical;
  items.alignment = UIStackViewAlignmentCenter;
  items.spacing = 15;
  for (NSString *name in @[ @"Kho câu lệnh · Chạm để chạy", @"Cài Starling #312", @"Agent trên máy" ]) {
    UIButton *button = [self button:name action:@selector(shortcut:)];
    button.tag = items.arrangedSubviews.count;
    UIButtonConfiguration *config = [UIButtonConfiguration tintedButtonConfiguration];
    config.title = name;
    config.cornerStyle = UIButtonConfigurationCornerStyleCapsule;
    config.image =
        [UIImage systemImageNamed:@[ @"text.book.closed", @"arrow.down.app", @"cpu" ][button.tag - 2]];
    config.imagePadding = 9;
    button.configuration = config;
    [items addArrangedSubview:button];
  }
  [bg addSubview:items];
  items.translatesAutoresizingMaskIntoConstraints = NO;
  [NSLayoutConstraint activateConstraints:@[
    [items.centerXAnchor constraintEqualToAnchor:bg.centerXAnchor],
    [items.centerYAnchor constraintEqualToAnchor:bg.centerYAnchor]
  ]];
  return bg;
}
- (void)shortcut:(UIButton *)button {
  if (button.tag == 2)
    [self commands];
  else if (button.tag == 3)
    [self runCommand:21];
  else
    [self agent];
}
- (NSInteger)tableView:(UITableView *)table numberOfRowsInSection:(NSInteger)section {
  return self.lines.count;
}
- (UITableViewCell *)tableView:(UITableView *)table cellForRowAtIndexPath:(NSIndexPath *)index {
  NSArray *entry = self.lines[index.row];
  BOOL user = [entry[1] boolValue];
  NSString *key = user ? @"mine" : @"reply";
  UITableViewCell *cell = [table dequeueReusableCellWithIdentifier:key];
  if (!cell) {
    cell = [[UITableViewCell alloc] initWithStyle:UITableViewCellStyleDefault reuseIdentifier:key];
    cell.backgroundColor = UIColor.clearColor;
    UITextView *body = [UITextView new];
    body.tag = 101;
    body.editable = NO;
    body.scrollEnabled = NO;
    body.backgroundColor =
        user ? [UIColor colorWithRed:.22 green:.2 blue:.33 alpha:1] : UIColor.clearColor;
    body.layer.cornerRadius = 18;
    body.textContainerInset = user ? UIEdgeInsetsMake(10, 10, 10, 10) : UIEdgeInsetsMake(3, 0, 3, 0);
    body.translatesAutoresizingMaskIntoConstraints = NO;
    UIView *v = cell.contentView;
    [v addSubview:body];
    [NSLayoutConstraint activateConstraints:@[
      [body.topAnchor constraintEqualToAnchor:v.topAnchor constant:9],
      [body.bottomAnchor constraintEqualToAnchor:v.bottomAnchor constant:-9],
      [body.trailingAnchor constraintEqualToAnchor:v.trailingAnchor constant:-3]
    ]];
    if (user) {
      [body.widthAnchor constraintLessThanOrEqualToAnchor:v.widthAnchor multiplier:.86].active = YES;
    } else
      [body.leadingAnchor constraintEqualToAnchor:v.leadingAnchor constant:2].active = YES;
  }
  UITextView *body = (UITextView *)[cell.contentView viewWithTag:101];
  NSMutableAttributedString *msg = [NSMutableAttributedString new];
  if (!user)
    [msg appendAttributedString:[[NSAttributedString alloc]
                                    initWithString:@"✦  Horizon\n"
                                        attributes:@{
                                          NSFontAttributeName : [UIFont boldSystemFontOfSize:14],
                                          NSForegroundColorAttributeName : self.view.tintColor
                                        }]];
  NSMutableParagraphStyle *style = [NSMutableParagraphStyle new];
  style.lineSpacing = 4;
  style.paragraphSpacingBefore = 5;
  [msg appendAttributedString:[[NSAttributedString alloc]
                                  initWithString:entry[0]
                                      attributes:@{
                                        NSParagraphStyleAttributeName : style,
                                        NSForegroundColorAttributeName : UIColor.labelColor,
                                        NSFontAttributeName : [UIFont systemFontOfSize:16]
                                      }]];
  body.attributedText = msg;
  return cell;
}
- (void)line:(NSString *)text user:(BOOL)user {
  self.history.backgroundView.hidden = YES;
  [self.lines addObject:@[ text, @(user) ]];
  NSIndexPath *path = [NSIndexPath indexPathForRow:self.lines.count - 1 inSection:0];
  [self.history insertRowsAtIndexPaths:@[ path ] withRowAnimation:UITableViewRowAnimationFade];
  [self.history scrollToRowAtIndexPath:path
                      atScrollPosition:UITableViewScrollPositionBottom
                              animated:YES];
}
- (void)configure {
  if (self.busy)
    return;
  UIAlertController *a =
      [UIAlertController alertControllerWithTitle:@"AI · Chat Completions"
                                          message:@"Tin nhắn gửi tới API đã chọn, có thể tính phí. Khóa "
                                                  @"chỉ giữ trong RAM. Chat sẽ được đặt lại."
                                   preferredStyle:1];
  for (NSString *v in @[ @"https://api.openai.com/v1/chat/completions", @"Model ID", @"API key" ])
    [a addTextFieldWithConfigurationHandler:^(UITextField *f) {
      f.placeholder = v;
      f.autocapitalizationType = 0;
      f.autocorrectionType = UITextAutocorrectionTypeNo;
      f.secureTextEntry = [v isEqual:@"API key"];
      if ([v hasPrefix:@"https"])
        f.text = self.endpoint ?: v;
    }];
  [a addAction:[UIAlertAction actionWithTitle:@"Local"
                                        style:0
                                      handler:^(UIAlertAction *x) {
                                        self.engine = nil;
                                        self.key = nil;
                                        [self.model setTitle:@"Local ▾" forState:0];
                                        [self clearChat];
                                      }]];
  [a addAction:[UIAlertAction
                   actionWithTitle:@"Kết nối"
                             style:0
                           handler:^(UIAlertAction *x) {
                             NSURL *u = [NSURL URLWithString:a.textFields[0].text];
                             if (![u.scheme.lowercaseString isEqual:@"https"] || !u.host.length ||
                                 u.user || u.password || u.query || !a.textFields[1].text.length ||
                                 !a.textFields[2].text.length) {
                               [self notice:@"Cần URL HTTPS đầy đủ, model và API key."];
                               return;
                             }
                             self.endpoint = u.absoluteString;
                             self.engine = a.textFields[1].text;
                             self.key = a.textFields[2].text;
                             [self.model setTitle:@"AI ▾" forState:0];
                             [self clearChat];
                             [self line:[NSString stringWithFormat:@"%@ · %@", u.host, self.engine]
                                   user:NO];
                           }]];
  [self display:a];
}
- (void)display:(UIAlertController *)a {
  [a addAction:[UIAlertAction actionWithTitle:@"Hủy" style:UIAlertActionStyleCancel handler:nil]];
  a.popoverPresentationController.sourceView = self.view;
  [self presentViewController:a animated:YES completion:nil];
}

- (void)submit {
  NSString *s =
      [self.prompt.text stringByTrimmingCharactersInSet:NSCharacterSet.whitespaceAndNewlineCharacterSet];
  if (!s.length || self.busy)
    return;
  self.prompt.text = @"";
  [self resizeDraft];
  [self line:s user:YES];
  if (self.engine) {
    [self ask:s];
    return;
  }
  NSString *q = [self fold:s];
  if ([q isEqual:@"kho lenh"] || [q isEqual:@"help"]) {
    [self commands];
    return;
  }
  NSInteger idx = 0;
  for (NSArray *row in self.catalog) {
    if ([[self fold:row[0]] isEqual:q]) {
      [self runCommand:idx];
      return;
    }
    idx++;
  }
  q = s.lowercaseString;
  if ([q isEqual:@"agent"]) {
    [self agent];
    return;
  }
  if ([@[ @"kiểm tra", @"kiểm tra code", @"kiểm tra main.m" ] containsObject:q]) {
    [self plan:10];
    return;
  }
  if ([q isEqual:@"sao lưu"]) {
    [self plan:11];
    return;
  }
  if ([q isEqual:@"sao lưu và build"]) {
    [self plan:12];
    return;
  }
  if ([@[ @"hi", @"hello", @"chào", @"xin chào" ] containsObject:q]) {
    [self line:@"Chào mày! Đang ở chế độ Local. Gõ “thống kê” để xem main.m hoặc chọn Local ▾ để kết "
               @"nối AI."
          user:NO];
    return;
  }
  if ([q isEqual:@"build"] || [q isEqual:@"build ipa"]) {
    [self buildIPA];
    return;
  }
  if ([q isEqual:@"actions"]) {
    [self actions];
    return;
  }
  if ([q isEqual:@"lưu"]) {
    [self saveCode];
    return;
  }
  if ([q isEqual:@"thống kê"]) {
    [self line:[NSString
                   stringWithFormat:@"main.m · %lu dòng · %lu byte",
                                    (unsigned long)[self.editor.text componentsSeparatedByString:@"\n"]
                                        .count,
                                    (unsigned long)[self.editor.text
                                        lengthOfBytesUsingEncoding:NSUTF8StringEncoding]]
          user:NO];
    return;
  }
  [self line:@"Gõ “agent” để chọn tác vụ hoặc “kiểm tra code”. Chọn Local ▾ để chat bằng AI." user:NO];
}
// Never forward bearer credentials through redirects.
- (void)URLSession:(NSURLSession *)session
                          task:(NSURLSessionTask *)task
    willPerformHTTPRedirection:(NSHTTPURLResponse *)response
                    newRequest:(NSURLRequest *)request
             completionHandler:(void (^)(NSURLRequest *))completionHandler {
  completionHandler(nil);
}
- (void)post:(NSString *)url
       token:(NSString *)token
        body:(NSDictionary *)body
        done:(void (^)(NSInteger, NSData *, NSString *))done {
  NSMutableURLRequest *r = [NSMutableURLRequest requestWithURL:[NSURL URLWithString:url]];
  r.HTTPMethod = @"POST";
  r.timeoutInterval = 90;
  [r setValue:[@"Bearer " stringByAppendingString:token] forHTTPHeaderField:@"Authorization"];
  [r setValue:@"application/json" forHTTPHeaderField:@"Content-Type"];
  r.HTTPBody = [NSJSONSerialization dataWithJSONObject:body options:0 error:nil];
  NSURLSession *session =
      [NSURLSession sessionWithConfiguration:NSURLSessionConfiguration.ephemeralSessionConfiguration
                                    delegate:self
                               delegateQueue:NSOperationQueue.mainQueue];
  [[session dataTaskWithRequest:r
              completionHandler:^(NSData *d, NSURLResponse *response, NSError *e) {
                done([(NSHTTPURLResponse *)response statusCode], d, e.localizedDescription);
              }] resume];
  [session finishTasksAndInvalidate];
}
- (void)ask:(NSString *)s {
  self.busy = YES;
  self.send.enabled = NO;
  [self.send setTitle:@"…" forState:0];
  NSDictionary *msg = @{@"role" : @"user", @"content" : s};
  [self post:self.endpoint
       token:self.key
        body:@{@"model" : self.engine, @"messages" : [self.messages arrayByAddingObject:msg]}
        done:^(NSInteger status, NSData *d, NSString *error) {
          self.busy = NO;
          self.send.enabled = YES;
          [self.send setTitle:@"↑" forState:0];
          id json = d ? [NSJSONSerialization JSONObjectWithData:d options:0 error:nil] : nil;
          id choices = [json isKindOfClass:NSDictionary.class] ? json[@"choices"] : nil;
          id first = [choices isKindOfClass:NSArray.class] ? [choices firstObject] : nil;
          id message = [first isKindOfClass:NSDictionary.class] ? first[@"message"] : nil;
          id result = [message isKindOfClass:NSDictionary.class] ? message[@"content"] : nil;
          if (status != 200 || ![result isKindOfClass:NSString.class] || ![result length]) {
            [self line:error
                           ?: [NSString stringWithFormat:
                                            @"HTTP %ld · kiểm tra endpoint, model, quyền và hạn mức.",
                                            (long)status]
                  user:NO];
            return;
          }
          [self.messages addObjectsFromArray:@[ msg, @{@"role" : @"assistant", @"content" : result} ]];
          if (self.messages.count > 12)
            [self.messages removeObjectsInRange:NSMakeRange(0, 2)];
          [self line:result user:NO];
        }];
}
- (void)guide {
  [self cards:NO];
}
- (void)agent {
  [self cards:YES];
}
- (void)cards:(BOOL)agent {
  [self hideKeys];
  UIViewController *sheet = [UIViewController new];
  sheet.overrideUserInterfaceStyle = UIUserInterfaceStyleDark;
  sheet.view.backgroundColor = self.view.backgroundColor;
  sheet.sheetPresentationController.prefersGrabberVisible = YES;
  UIScrollView *scroll = [UIScrollView new];
  scroll.translatesAutoresizingMaskIntoConstraints = NO;
  [sheet.view addSubview:scroll];
  UIStackView *list = [UIStackView new];
  list.axis = UILayoutConstraintAxisVertical;
  list.spacing = 12;
  list.translatesAutoresizingMaskIntoConstraints = NO;
  [scroll addSubview:list];
  UILayoutGuide *safe = sheet.view.safeAreaLayoutGuide, *content = scroll.contentLayoutGuide;
  [NSLayoutConstraint activateConstraints:@[
    [scroll.leadingAnchor constraintEqualToAnchor:safe.leadingAnchor],
    [scroll.trailingAnchor constraintEqualToAnchor:safe.trailingAnchor],
    [scroll.topAnchor constraintEqualToAnchor:safe.topAnchor],
    [scroll.bottomAnchor constraintEqualToAnchor:safe.bottomAnchor],
    [list.widthAnchor constraintEqualToAnchor:scroll.frameLayoutGuide.widthAnchor constant:-32],
    [list.leadingAnchor constraintEqualToAnchor:content.leadingAnchor constant:16],
    [list.trailingAnchor constraintEqualToAnchor:content.trailingAnchor constant:-16],
    [list.topAnchor constraintEqualToAnchor:content.topAnchor constant:24],
    [list.bottomAnchor constraintEqualToAnchor:content.bottomAnchor constant:-18]
  ]];
  UIImageView *art = [[UIImageView alloc] initWithImage:[UIImage imageNamed:@"Guide.jpg"]];
  art.contentMode = UIViewContentModeScaleAspectFit;
  [art.heightAnchor constraintEqualToConstant:118].active = YES;
  [list addArrangedSubview:art];
  UILabel *header = [UILabel new];
  header.text = agent ? @"Agent trên máy" : @"Bắt đầu với Horizon";
  header.font = [UIFont boldSystemFontOfSize:23];
  header.textAlignment = NSTextAlignmentCenter;
  [list addArrangedSubview:header];
  NSArray *rows=agent?@[
 @[@"doc.text.magnifyingglass",@"Kiểm tra main.m",@"Đếm dòng, tìm TODO và kiểm tra điểm vào. Không gửi mạng."],
 @[@"externaldrive.badge.plus",@"Sao lưu bản nháp",@"Tạo bản .m riêng, không ghi đè main.m."],
 @[@"hammer.fill",@"Sao lưu → Lưu → Build IPA",@"Xem kế hoạch trước khi chạy Python và Clang."],
 @[@"square.and.arrow.up",@"Chia sẻ bản sao",@"Chọn nơi lưu file .m, không cần compiler."]]:@[
 @[@"cpu",@"Agent · miễn phí",@"Chọn kiểm tra, sao lưu hoặc build trên máy. Không cần API."],
 @[@"shippingbox.fill",@"Cài gói Developer",@"Một chạm thêm 3 mẫu: UIKit, RAM và Kiểm thử. Không cần JSON."],
 @[@"puzzlepiece.extension.fill",@"Dùng Skills",@"Chọn mẫu → đính kèm main.m hoặc Log → xem lại → gửi bằng AI."],
 @[@"doc.on.clipboard",@"Nhập gói từ clipboard",@"Copy JSON dạng {\"Tên\":\"Prompt\"} rồi bấm đây. Trùng tên sẽ thay thế."],
 @[@"sparkles",@"Kết nối AI",@"Nhập URL Chat Completions, model và khóa của nhà cung cấp. Có thể tính phí."],
 @[@"icloud.and.arrow.up",@"GitHub Actions",@"Chọn repo, workflow và nhánh đã push. Xem lại trước khi chạy CI."]];
  NSInteger n = 0;
  for (NSArray *row in rows) {
    UIButton *b = [self button:row[1] action:@selector(pickCard:)];
    b.tag = (agent ? 10 : 0) + n++;
    UIButtonConfiguration *c = [UIButtonConfiguration tintedButtonConfiguration];
    c.title = row[1];
    c.subtitle = row[2];
    c.titleAlignment = UIButtonConfigurationTitleAlignmentLeading;
    c.subtitleLineBreakMode = NSLineBreakByWordWrapping;
    c.titlePadding = 5;
    c.image = [UIImage systemImageNamed:row[0]
                      withConfiguration:[UIImageSymbolConfiguration
                                            configurationWithPointSize:23
                                                                weight:UIImageSymbolWeightMedium]];
    c.imagePadding = 15;
    c.contentInsets = NSDirectionalEdgeInsetsMake(15, 14, 15, 14);
    c.baseForegroundColor = @[
      self.view.tintColor, UIColor.systemMintColor, UIColor.systemCyanColor, UIColor.systemOrangeColor
    ][b.tag % 4];
    b.configuration = c;
    b.contentHorizontalAlignment = UIControlContentHorizontalAlignmentLeading;
    [list addArrangedSubview:b];
  }
  UIButton *close = [self button:@"Đóng" action:@selector(pickCard:)];
  close.tag = 99;
  [list addArrangedSubview:close];
  [self presentViewController:sheet animated:YES completion:nil];
}
- (void)pickCard:(UIButton *)button {
  NSInteger choice = button.tag;
  [self
      dismissViewControllerAnimated:YES
                         completion:^{
                           switch (choice) {
                           case 0:
                             [self agent];
                             break;
                           case 1: {
                             NSMutableDictionary *pack = [@{
                               @"UIKit" : @"Kiểm tra Auto Layout và Dynamic Type của code sau.",
                               @"RAM" : @"Tìm retain cycle và điểm cấp phát bộ nhớ lớn trong code sau.",
                               @"Kiểm thử" : @"Viết các bước kiểm thử cho chức năng sau trên iOS 16."
                             } mutableCopy];
                             for (NSString *name in self.skills)
                               [pack removeObjectForKey:name];
                             if (pack.count)
                               [self addPack:pack];
                             else
                               [self notice:@"Các tên skill đã có. Chọn Dùng Skills."];
                             break;
                           }
                           case 2:
                             [self showSkills];
                             break;
                           case 3:
                             [self install];
                             break;
                           case 4:
                             [self configure];
                             break;
                           case 5:
                             [self actions];
                             break;
                           case 10:
                           case 11:
                           case 12:
                           case 13:
                             [self plan:choice];
                             break;
                           default:
                             break;
                           }
                         }];
}
- (void)plan:(NSInteger)choice {
  if (!self.buildButton.enabled) {
    [self notice:@"Đợi build kết thúc."];
    return;
  }
  NSString *source = self.editor.text;
  self.tabs.selectedSegmentIndex = 0;
  [self switchTab];
  if (choice == 10) {
    NSUInteger lines = [source componentsSeparatedByString:@"\n"].count,
               todo = [source componentsSeparatedByString:@"TODO"].count - 1;
    [self line:[NSString
                   stringWithFormat:
                       @"Kiểm tra nhanh · %lu dòng · %lu TODO\n%@\n%@\nChỉ dò văn bản, chưa compile.",
                       (unsigned long)lines, (unsigned long)todo,
                       [source containsString:@"UIApplicationMain"] ? @"✓ Có UIApplicationMain"
                                                                    : @"Không thấy UIApplicationMain",
                       [source containsString:@"UIKit/"] ? @"✓ Có UIKit" : @"Không thấy UIKit/"]
          user:NO];
    return;
  }
  BOOL build = choice == 12;
  UIAlertController *a = [UIAlertController
      alertControllerWithTitle:@"Kế hoạch · Local"
                       message:
                           build ? @"1. Sao lưu bản nháp và main.m cũ.\n2. Ghi bản nháp vào main.m.\n3. "
                                   @"Build PocketDemo.ipa trên máy. Nếu lỗi, bản sao vẫn còn."
                                 : (choice == 13 ? @"Tạo bản sao .m trong Documents rồi mở bảng chia sẻ."
                                                 : @"Lưu bản nháp thành file .m mới trong Documents. "
                                                   @"Không sửa main.m.")
                preferredStyle:1];
  [a addAction:[UIAlertAction
                   actionWithTitle:@"Thực hiện"
                             style:0
                           handler:^(UIAlertAction *x) {
                             NSString *name =
                                 [NSString stringWithFormat:@"Draft-%@.m", NSUUID.UUID.UUIDString];
                             NSString *path = [self path:name];
                             NSError *error = nil;
                             if (![source writeToFile:path
                                           atomically:YES
                                             encoding:NSUTF8StringEncoding
                                                error:&error]) {
                               [self line:error.localizedDescription ?: @"Không thể sao lưu" user:NO];
                               return;
                             }
                             [self line:[@"✓ Đã lưu " stringByAppendingString:name] user:NO];
                             if (build) {
                               NSFileManager *fm = NSFileManager.defaultManager;
                               NSString *old = [self path:@"main.m"];
                               if ([fm fileExistsAtPath:old] &&
                                   ![fm copyItemAtPath:old
                                                toPath:[self path:[@"Before-"
                                                                      stringByAppendingString:name]]
                                                 error:&error]) {
                                 [self line:error.localizedDescription ?: @"Không sao lưu được main.m"
                                       user:NO];
                                 return;
                               }
                               [self buildIPA];
                             }
                             if (choice == 13) {
                               UIActivityViewController *share = [[UIActivityViewController alloc]
                                   initWithActivityItems:@[ [NSURL fileURLWithPath:path] ]
                                   applicationActivities:nil];
                               share.popoverPresentationController.sourceView = self.view;
                               [self presentViewController:share animated:YES completion:nil];
                             }
                           }]];
  [self display:a];
}

- (void)showSkills {
  UIAlertController *a =
      [UIAlertController alertControllerWithTitle:@"Skills & Plugins"
                                          message:@"Gói JSON chỉ thêm prompt, không chạy script."
                                   preferredStyle:0];
  NSDictionary *base = @{
    @"Review" : @"Review code Objective-C dưới đây, chỉ ra lỗi và cách sửa.",
    @"Debug" : @"Phân tích log build iOS sau và đề xuất bản sửa."
  };
  NSMutableDictionary *all = [self.skills mutableCopy];
  [all addEntriesFromDictionary:base];
  for (NSString *name in [all.allKeys sortedArrayUsingSelector:@selector(compare:)])
    [a addAction:[UIAlertAction actionWithTitle:name
                                          style:0
                                        handler:^(UIAlertAction *x) {
                                          self.tabs.selectedSegmentIndex = 0;
                                          [self switchTab];
                                          self.prompt.text = all[name];
                                          [self resizeDraft];
                                          [self.prompt becomeFirstResponder];
                                        }]];
  for (NSString *item in @[ @"main.m", @"Log" ])
    [a addAction:
            [UIAlertAction
                actionWithTitle:[@"Đính kèm " stringByAppendingString:item]
                          style:0
                        handler:^(UIAlertAction *x) {
                          if (!self.engine) {
                            [self notice:@"Chọn AI trước khi đính kèm."];
                            return;
                          }
                          NSString *text = [item isEqual:@"Log"] ? self.console.text : self.editor.text;
                          UIAlertController *b = [UIAlertController
                              alertControllerWithTitle:@"Thêm vào bản nháp?"
                                               message:[NSString
                                                           stringWithFormat:
                                                               @"Khi bấm ↑, %@ sẽ nhận nội dung này và "
                                                               @"có thể nhận lại trong lịch sử chat. "
                                                               @"Kiểm tra bí mật trước khi gửi.",
                                                               [NSURL URLWithString:self.endpoint].host]
                                        preferredStyle:1];
                          [b addAction:[UIAlertAction actionWithTitle:@"Thêm"
                                                                style:0
                                                              handler:^(UIAlertAction *y) {
                                                                self.tabs.selectedSegmentIndex = 0;
                                                                [self switchTab];
                                                                self.prompt.text = [NSString
                                                                    stringWithFormat:@"%@\n%@:\n%@",
                                                                                     self.prompt.text,
                                                                                     item, text];
                                                                [self resizeDraft];
                                                              }]];
                          [self display:b];
                        }]];
  [a addAction:[UIAlertAction actionWithTitle:@"Cài JSON từ clipboard"
                                        style:0
                                      handler:^(UIAlertAction *x) {
                                        [self install];
                                      }]];
  if (self.skills.count)
    [a addAction:[UIAlertAction actionWithTitle:@"Gỡ toàn bộ gói đã cài"
                                          style:UIAlertActionStyleDestructive
                                        handler:^(UIAlertAction *x) {
                                          [self.skills removeAllObjects];
                                          [NSUserDefaults.standardUserDefaults
                                              removeObjectForKey:@"skills"];
                                        }]];
  [self display:a];
}
- (void)install {
  NSData *d = [UIPasteboard.generalPasteboard.string dataUsingEncoding:NSUTF8StringEncoding];
  id pack = d.length && d.length < 32768 ? [NSJSONSerialization JSONObjectWithData:d options:0 error:nil]
                                         : nil;
  [self addPack:pack];
}
- (void)addPack:(id)pack {
  if (![pack isKindOfClass:NSDictionary.class] || ![pack count]) {
    [self notice:@"Cần JSON: {\"Tên skill\":\"Prompt\"} dưới 32 KB"];
    return;
  }
  NSMutableDictionary *next = [self.skills mutableCopy];
  for (NSString *k in pack) {
    if (!k.length || k.length > 32 || [@[ @"Review", @"Debug" ] containsObject:k] ||
        ![pack[k] isKindOfClass:NSString.class] || ![pack[k] length] || [pack[k] length] > 2000) {
      [self notice:@"Tên hoặc prompt không hợp lệ."];
      return;
    }
    next[k] = pack[k];
  }
  if (next.count > 20) {
    [self notice:@"Tối đa 20 skill."];
    return;
  }
  self.skills = next;
  [NSUserDefaults.standardUserDefaults setObject:next forKey:@"skills"];
  [self notice:@"Đã cài! Mở ＋ Menu → Dùng Skills."];
}
// Display text and local command routing share the same catalog.
- (NSArray *)catalog {
  return @[
    @[ @"Build Actions", @"icloud.and.arrow.up", @"GitHub · chạy workflow trên nhánh đã push" ],
    @[ @"Xem Actions", @"clock.arrow.circlepath", @"Mở danh sách các lần chạy Starling trên GitHub" ],
    @[
      @"Tải IPA", @"arrow.down.circle",
      @"Dán link HTTPS trực tiếp · không nhận trang web hay ZIP artifact"
    ],
    @[ @"Cài IPA", @"square.and.arrow.up", @"Chọn file trong Tệp → chia sẻ tới TrollStore" ],
    @[ @"Xuất IPA", @"shippingbox", @"Chia sẻ PocketDemo.ipa đã build trên máy" ],
    @[ @"Xem lỗi", @"exclamationmark.triangle", @"Lọc lỗi và cảnh báo từ build.log trên máy" ],
    @[ @"Test FPS", @"speedometer", @"Đo nhịp hiển thị Horizon trong 5 giây, không đo game khác" ],
    @[ @"Build IPA", @"hammer", @"Sao lưu, lưu main.m và biên dịch trên máy" ],
    @[ @"Xem log", @"doc.text", @"Mở console build trên máy" ],
    @[
      @"Chia sẻ log", @"square.and.arrow.up",
      @"Xuất build.log · kiểm tra đường dẫn riêng tư trước khi gửi"
    ],
    @[ @"Kiểm tra code", @"checkmark.seal", @"Tìm TODO và kiểm tra điểm vào main.m" ],
    @[ @"Sao lưu", @"externaldrive", @"Tạo bản sao .m của bản nháp" ],
    @[ @"Xuất code", @"doc.on.doc", @"Sao lưu rồi mở bảng chia sẻ" ],
    @[ @"Mở code", @"chevron.left.forwardslash.chevron.right", @"Chỉnh sửa main.m" ],
    @[ @"Thông tin máy", @"iphone", @"iOS, bộ nhớ vật lý và tần số màn hình tối đa" ],
    @[ @"Agent", @"cpu", @"Mở kế hoạch tác vụ cục bộ" ],
    @[ @"Cài Skills", @"puzzlepiece.extension", @"Hướng dẫn và gói Developer" ],
    @[ @"Kết nối AI", @"sparkles", @"Cấu hình nhà cung cấp Chat Completions" ],
    @[ @"Bản phát hành", @"tag", @"Mở GitHub Releases của dự án" ],
    @[ @"Bản sao", @"folder", @"Chọn bản sao main.m đã lưu để xuất" ],
    @[ @"Luros Bridge", @"terminal", @"Sao chép lệnh build bản nháp trong Luros Terminal" ],
    @[ @"Cài Starling #312", @"arrow.down.app", @"Chọn ZIP gốc → kiểm SHA256 → giải nén → TrollStore" ],
    @[ @"Tải Starling #312", @"safari", @"Mở artifact GitHub · đăng nhập để tải ZIP" ],
    @[ @"Starling qua Luros", @"terminal", @"Sao chép lệnh kiểm tra và tách IPA trong PocketStudio" ],
    @[ @"Tại sao build lỗi?", @"questionmark.circle", @"Hướng dẫn xử lý EPERM và linker" ],
    @[ @"Cách cài Starling", @"book", @"Hướng dẫn từng bước, không cần API" ]
  ];
}
- (void)commands {
  [self hideKeys];
  UIViewController *sheet = [UIViewController new];
  sheet.title = @"Kho lệnh · Chạm để chạy";
  sheet.navigationItem.rightBarButtonItem =
      [[UIBarButtonItem alloc] initWithBarButtonSystemItem:UIBarButtonSystemItemDone
                                                    target:self
                                                    action:@selector(closeCommands)];
  UISearchBar *search = [UISearchBar new];
  search.placeholder = @"Tìm lệnh · ví dụ: cai ipa";
  search.delegate = self;
  UIScrollView *scroll = [UIScrollView new];
  scroll.keyboardDismissMode = UIScrollViewKeyboardDismissModeOnDrag;
  UIStackView *outer = [[UIStackView alloc] initWithArrangedSubviews:@[ search, scroll ]];
  outer.axis = UILayoutConstraintAxisVertical;
  outer.translatesAutoresizingMaskIntoConstraints = NO;
  [sheet.view addSubview:outer];
  UIStackView *list = [UIStackView new];
  list.axis = UILayoutConstraintAxisVertical;
  list.spacing = 9;
  list.translatesAutoresizingMaskIntoConstraints = NO;
  [scroll addSubview:list];
  self.commandList = list;
  UILayoutGuide *g = sheet.view.safeAreaLayoutGuide, *c = scroll.contentLayoutGuide;
  [NSLayoutConstraint activateConstraints:@[
    [outer.topAnchor constraintEqualToAnchor:g.topAnchor],
    [outer.bottomAnchor constraintEqualToAnchor:sheet.view.keyboardLayoutGuide.topAnchor],
    [outer.leadingAnchor constraintEqualToAnchor:g.leadingAnchor],
    [outer.trailingAnchor constraintEqualToAnchor:g.trailingAnchor],
    [list.topAnchor constraintEqualToAnchor:c.topAnchor constant:12],
    [list.bottomAnchor constraintEqualToAnchor:c.bottomAnchor constant:-18],
    [list.leadingAnchor constraintEqualToAnchor:c.leadingAnchor constant:14],
    [list.trailingAnchor constraintEqualToAnchor:c.trailingAnchor constant:-14],
    [list.widthAnchor constraintEqualToAnchor:scroll.frameLayoutGuide.widthAnchor constant:-28]
  ]];
  NSArray *rows = self.catalog;
  for (NSInteger j = 0; j < rows.count; j++) {
    NSInteger idx = (j + 21) % rows.count;
    NSArray *row = rows[idx];
    UIButton *b = [self button:row[0] action:@selector(runCard:)];
    b.tag = idx;
    UIButtonConfiguration *cfg = [UIButtonConfiguration tintedButtonConfiguration];
    cfg.title = row[0];
    cfg.subtitle = row[2];
    cfg.titleAlignment = UIButtonConfigurationTitleAlignmentLeading;
    cfg.subtitleLineBreakMode = NSLineBreakByWordWrapping;
    cfg.image = [UIImage systemImageNamed:row[1]];
    cfg.imagePadding = 14;
    cfg.titlePadding = 4;
    cfg.contentInsets = NSDirectionalEdgeInsetsMake(14, 14, 14, 14);
    cfg.baseForegroundColor =
        @[ self.view.tintColor, UIColor.systemMintColor, UIColor.systemCyanColor ][b.tag % 3];
    b.configuration = cfg;
    b.contentHorizontalAlignment = UIControlContentHorizontalAlignmentLeading;
    [list addArrangedSubview:b];
  }
  sheet.view.backgroundColor = self.view.backgroundColor;
  UINavigationController *nav = [[UINavigationController alloc] initWithRootViewController:sheet];
  nav.overrideUserInterfaceStyle = UIUserInterfaceStyleDark;
  [self presentViewController:nav animated:YES completion:nil];
}
- (void)closeCommands {
  [self dismissViewControllerAnimated:YES completion:nil];
}
- (NSString *)fold:(NSString *)s {
  return [[s.lowercaseString stringByReplacingOccurrencesOfString:@"đ" withString:@"d"]
      stringByFoldingWithOptions:NSDiacriticInsensitiveSearch
                          locale:NSLocale.currentLocale];
}
- (void)searchBar:(UISearchBar *)bar textDidChange:(NSString *)text {
  NSArray *rows = self.catalog;
  for (UIView *v in self.commandList.arrangedSubviews)
    v.hidden = text.length && ![[self fold:[rows[v.tag] componentsJoinedByString:@" "]]
                                  containsString:[self fold:text]];
  [(UIScrollView *)self.commandList.superview setContentOffset:CGPointZero];
}
- (void)runCard:(UIButton *)b {
  NSInteger i = b.tag;
  [self dismissViewControllerAnimated:YES
                           completion:^{
                             [self line:self.catalog[i][0] user:YES];
                             [self runCommand:i];
                           }];
}
- (void)shareFile:(NSURL *)url {
  if (![NSFileManager.defaultManager isReadableFileAtPath:url.path]) {
    [self notice:@"Chưa có file. Hãy build trước."];
    return;
  }
  UIActivityViewController *a = [[UIActivityViewController alloc] initWithActivityItems:@[ url ]
                                                                  applicationActivities:nil];
  a.popoverPresentationController.sourceView = self.view;
  [self presentViewController:a animated:YES completion:nil];
}
- (void)runCommand:(NSInteger)i {
  NSString *log = [self path:@"build.log"];
  switch (i) {
  case 21: {
    UIAlertController *a =
        [UIAlertController alertControllerWithTitle:@"Starling #312 · thử nghiệm"
                                            message:@"CI lỗi lint sau khi tạo IPA. Sao lưu world trước. "
                                                    @"Giữ ZIP gốc từ GitHub, không giải nén trước."
                                     preferredStyle:1];
    [a addAction:[UIAlertAction actionWithTitle:@"Tải ZIP từ GitHub"
                                          style:0
                                        handler:^(UIAlertAction *x) {
                                          [self runCommand:22];
                                        }]];
    [a addAction:[UIAlertAction actionWithTitle:@"Đã có ZIP · Chọn trong Tệp"
                                          style:0
                                        handler:^(UIAlertAction *x) {
                                          [self runCommand:3];
                                        }]];
    [self display:a];
    break;
  }
  case 22:
    [UIApplication.sharedApplication
                  openURL:[NSURL URLWithString:
                                     @"https://github.com/vetcuongje-boop/horizon-pocket-edition-ios/"
                                     @"actions/runs/49774928784/artifacts/16992624079"]
                  options:@{}
        completionHandler:nil];
    break;
  case 23:
    UIPasteboard.generalPasteboard.string = @"python3 -I Horizon060.zip starling";
    [self line:@"Đã chép lệnh. Dán ở PocketStudio $ trong Luros. Cần ZIP horizon-pe-trollstore-312.zip "
               @"tại đó hoặc gh đã đăng nhập. Mở Starling-312.ipa bằng TrollStore."
          user:NO];
    break;
  case 24:
    [self line:@"EPERM: dùng Luros Bridge để chuyển bản nháp sang Terminal. Undefined symbols: mở Xem "
               @"lỗi, kiểm tra framework thiếu ở bước Link."
          user:NO];
    break;
  case 25:
    [self line:@"Sao lưu world → Tải Starling #312 → đăng nhập GitHub → giữ ZIP trong Tệp → Cài "
               @"Starling #312 → Đã có ZIP → TrollStore → xác nhận. Không cần xóa game cũ."
          user:NO];
    break;
  case 0:
    [self actions];
    break;
  case 1:
  case 18: {
    NSString *url = [@"https://github.com/vetcuongje-boop/horizon-pocket-edition-ios/"
        stringByAppendingString:i == 1 ? @"actions/workflows/ios.yml" : @"releases"];
    [UIApplication.sharedApplication openURL:[NSURL URLWithString:url]
                                     options:@{}
                           completionHandler:nil];
    break;
  }
  case 2:
    [self downloadIPA];
    break;
  case 3: {
    UIDocumentPickerViewController *picker =
        [[UIDocumentPickerViewController alloc] initWithDocumentTypes:@[ @"public.data" ]
                                                               inMode:UIDocumentPickerModeImport];
    picker.delegate = self;
    [self presentViewController:picker animated:YES completion:nil];
    break;
  }
  case 4:
    [self offerIPA:[NSURL fileURLWithPath:[self path:@"PocketDemo.ipa"]]];
    break;
  case 5: {
    NSString *s = [NSString stringWithContentsOfFile:log encoding:NSUTF8StringEncoding error:nil];
    NSMutableArray *hits = [NSMutableArray new];
    for (NSString *line in [s componentsSeparatedByString:@"\n"]) {
      if ([line
              rangeOfString:
                  @"error|warning|undefined|not found|failed|lỗi|không|referenced from|denied|traceback"
                    options:NSRegularExpressionSearch | NSCaseInsensitiveSearch]
              .location != NSNotFound)
        [hits addObject:line];
      if (hits.count == 20)
        break;
    }
    [self line:hits.count
                   ? [hits componentsJoinedByString:@"\n"]
                   : (s.length ? @"Không khớp bộ lọc. Chọn Xem log để đọc đầy đủ." : self.console.text)
          user:NO];
    break;
  }
  case 6:
    if (!self.link) {
      self.frames = 0;
      self.startTime = 0;
      self.link = [CADisplayLink displayLinkWithTarget:self selector:@selector(frame:)];
      [self.link addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
      [self line:@"Đo trong 5 giây · giữ Horizon mở và cuộn chat…" user:NO];
    }
    break;
  case 7:
    [self plan:12];
    break;
  case 8: {
    NSString *saved = [NSString stringWithContentsOfFile:log encoding:NSUTF8StringEncoding error:nil];
    if (saved.length)
      self.console.text = saved;
    self.tabs.selectedSegmentIndex = 2;
    [self switchTab];
    break;
  }
  case 9:
    [self shareFile:[NSURL fileURLWithPath:log]];
    break;
  case 10:
  case 11:
    [self plan:i];
    break;
  case 12:
    [self plan:13];
    break;
  case 13:
    self.tabs.selectedSegmentIndex = 1;
    [self switchTab];
    break;
  case 14:
    [self line:[NSString stringWithFormat:@"iOS %@ · RAM %.1f GiB · tối đa %ld Hz",
                                          UIDevice.currentDevice.systemVersion,
                                          NSProcessInfo.processInfo.physicalMemory / 1073741824.,
                                          (long)UIScreen.mainScreen.maximumFramesPerSecond]
          user:NO];
    break;
  case 15:
    [self agent];
    break;
  case 16:
    [self guide];
    break;
  case 17:
    [self configure];
    break;
  case 20:
    [self handoff];
    break;
  case 19: {
    UIAlertController *a = [UIAlertController alertControllerWithTitle:@"Bản sao"
                                                               message:nil
                                                        preferredStyle:0];
    for (NSString *name in [NSFileManager.defaultManager contentsOfDirectoryAtPath:self.work error:nil])
      if ([name hasSuffix:@".m"] && ![name isEqual:@"main.m"])
        [a addAction:[UIAlertAction actionWithTitle:name
                                              style:0
                                            handler:^(UIAlertAction *x) {
                                              [self shareFile:[NSURL fileURLWithPath:[self path:name]]];
                                            }]];
    if (a.actions.count)
      [self display:a];
    else
      [self notice:@"Chưa có bản sao."];
    break;
  }
  }
}
- (void)handoff {
  NSData *d = [self.editor.text dataUsingEncoding:NSUTF8StringEncoding];
  if (!d.length || d.length > 65536) {
    [self notice:@"Cần bản nháp 1–65536 byte. Với file lớn hãy dùng Xuất code."];
    return;
  }
  unsigned char hash[CC_SHA256_DIGEST_LENGTH];
  CC_SHA256(d.bytes, (CC_LONG)d.length, hash);
  NSMutableString *hex = [NSMutableString string];
  for (int i = 0; i < CC_SHA256_DIGEST_LENGTH; i++)
    [hex appendFormat:@"%02x", hash[i]];
  NSString *cmd = [NSString
      stringWithFormat:@"STUDIO_CLANG=\"$(command -v clang)\" python3 -I Horizon060.zip bridge %@ '%@'",
                       hex, [d base64EncodedStringWithOptions:0]];
  UIAlertController *a = [UIAlertController
      alertControllerWithTitle:@"Build qua Luros Terminal"
                       message:[NSString stringWithFormat:
                                             @"1. Sao chép lệnh kèm main.m (%lu byte).\n2. Dán tại "
                                             @"PocketStudio $ có Horizon060.zip và nhấn Enter.\n3. Xem "
                                             @"log và IPA ở thư mục Bridge- mới.\n\nMã nguồn có thể lưu "
                                             @"trong lịch sử Terminal. Không dùng với dữ liệu bí mật.",
                                             (unsigned long)d.length]
                preferredStyle:1];
  [a addAction:[UIAlertAction actionWithTitle:@"Sao chép lệnh"
                                        style:0
                                      handler:^(UIAlertAction *x) {
                                        [UIPasteboard.generalPasteboard
                                            setItems:@[ @{@"public.utf8-plain-text" : cmd} ]
                                             options:@{
                                               UIPasteboardOptionLocalOnly : @YES,
                                               UIPasteboardOptionExpirationDate :
                                                   [NSDate dateWithTimeIntervalSinceNow:180]
                                             }];
                                      }]];
  [self display:a];
}
- (void)frame:(CADisplayLink *)link {
  if (!self.startTime) {
    self.startTime = link.timestamp;
    return;
  }
  self.frames++;
  double dt = link.timestamp - self.startTime;
  if (dt < 5)
    return;
  [link invalidate];
  self.link = nil;
  [self
      line:dt > 6
               ? @"Đo bị gián đoạn. Thử lại."
               : [NSString
                     stringWithFormat:
                         @"Horizon · %.1f FPS callback trung bình trong %.1f giây. Không phải FPS game.",
                         self.frames / dt, dt]
      user:NO];
}
- (void)documentPicker:(UIDocumentPickerViewController *)picker
    didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {
  NSURL *url = urls.firstObject;
  dispatch_async(dispatch_get_main_queue(), ^{
    if (url)
      [self offerIPA:url];
  });
}
// Only parse the pinned, single-file GitHub artifact, never arbitrary ZIPs.
- (NSURL *)unpack312:(NSURL *)url {
  NSData *d = [NSData dataWithContentsOfURL:url options:NSDataReadingMappedIfSafe error:nil];
  if (d.length != 60642351)
    return nil;
  unsigned char hash[CC_SHA256_DIGEST_LENGTH];
  CC_SHA256(d.bytes, (CC_LONG)d.length, hash);
  NSMutableString *hex = [NSMutableString string];
  for (int i = 0; i < 32; i++)
    [hex appendFormat:@"%02x", hash[i]];
  if (![hex isEqual:@"859a8210645b2ca97007ee7e1d108a7dea8f0624765b3d47cbc967b774ee516b"])
    return nil;
  const uint8_t *p = d.bytes;
  uint32_t (^readLE)(NSUInteger, int) = ^uint32_t(NSUInteger at, int n) {
    uint32_t x = 0;
    memcpy(&x, p + at, n);
    return x;
  };
  NSUInteger end = d.length - 22;
  while (end > 0 && readLE(end, 4) != 0x06054b50)
    end--;
  if (!end || readLE(end + 10, 2) != 1)
    return nil;
  NSUInteger c = readLE(end + 16, 4);
  if (c + 46 > end || readLE(c, 4) != 0x02014b50)
    return nil;
  NSUInteger start = readLE(c + 42, 4), size = readLE(c + 24, 4), packed = readLE(c + 20, 4),
             mode = readLE(c + 10, 2);
  if (size < 4 || size > 120000000 || start + 30 > c || readLE(start, 4) != 0x04034b50)
    return nil;
  NSUInteger off = start + 30 + readLE(start + 26, 2) + readLE(start + 28, 2);
  if (off + packed > c)
    return nil;
  NSMutableData *out = [NSMutableData dataWithLength:size];
  if (mode == 0 && size == packed)
    memcpy(out.mutableBytes, p + off, size);
  else if (mode != 8 || compression_decode_buffer(out.mutableBytes, size, p + off, packed, NULL,
                                                  COMPRESSION_ZLIB) != size)
    return nil;
  NSURL *file = [NSURL
      fileURLWithPath:[NSTemporaryDirectory() stringByAppendingPathComponent:@"Starling-312.ipa"]];
  return [out writeToURL:file atomically:YES] ? file : nil;
}
- (void)offerIPA:(NSURL *)url {
  if ([url.pathExtension.lowercaseString isEqual:@"zip"]) {
    [self line:@"Đang kiểm tra ZIP #312…" user:NO];
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
      NSURL *file = [self unpack312:url];
      dispatch_async(dispatch_get_main_queue(), ^{
        if (file) {
          [self line:@"✓ SHA256 #312 khớp. Đã tách IPA." user:NO];
          [self offerIPA:file];
        } else
          [self notice:@"Không đọc được ZIP #312 gốc. Kiểm tra file hoặc thử Starling qua Luros."];
      });
    });
    return;
  }
  NSFileHandle *h = [NSFileHandle fileHandleForReadingAtPath:url.path];
  NSData *magic = [h readDataOfLength:4];
  [h closeFile];
  if (![url.pathExtension.lowercaseString isEqual:@"ipa"] ||
      ![magic isEqual:[NSData dataWithBytes:"PK\003\004" length:4]]) {
    [self notice:@"Không thấy file .ipa có đầu ZIP hợp lệ."];
    return;
  }
  UIAlertController *a =
      [UIAlertController alertControllerWithTitle:url.lastPathComponent
                                          message:@"Chỉ cài file tin cậy. Chưa xác minh chữ ký. Chọn "
                                                  @"TrollStore trong bảng chia sẻ rồi xác nhận cài đặt."
                                   preferredStyle:1];
  [a addAction:[UIAlertAction actionWithTitle:@"Mở bảng chia sẻ"
                                        style:0
                                      handler:^(UIAlertAction *x) {
                                        [self shareFile:url];
                                      }]];
  [self display:a];
}
- (void)downloadIPA {
  if (self.downloading) {
    [self notice:@"Đang tải IPA."];
    return;
  }
  UIAlertController *a =
      [UIAlertController alertControllerWithTitle:@"Tải IPA"
                                          message:@"Link HTTPS công khai tới .ipa. Giữ ứng dụng mở. "
                                                  @"Chọn Lưu vào Tệp hoặc TrollStore khi tải xong."
                                   preferredStyle:1];
  [a addTextFieldWithConfigurationHandler:^(UITextField *f) {
    f.placeholder = @"https://…/App.ipa";
    f.keyboardType = UIKeyboardTypeURL;
    f.autocapitalizationType = 0;
    f.autocorrectionType = UITextAutocorrectionTypeNo;
  }];
  [a addAction:[UIAlertAction
                   actionWithTitle:@"Tải"
                             style:0
                           handler:^(UIAlertAction *x) {
                             NSURL *u = [NSURL URLWithString:a.textFields.firstObject.text];
                             if (![u.scheme.lowercaseString isEqual:@"https"] || !u.host.length ||
                                 u.user || u.password ||
                                 ![u.pathExtension.lowercaseString isEqual:@"ipa"]) {
                               [self notice:@"Cần đường dẫn HTTPS kết thúc bằng .ipa"];
                               return;
                             }
                             self.downloading = YES;
                             [self line:[@"Đang tải từ " stringByAppendingString:u.host] user:NO];
                             NSURLSession *session = [NSURLSession
                                 sessionWithConfiguration:NSURLSessionConfiguration
                                                              .ephemeralSessionConfiguration];
                             [[session
                                 downloadTaskWithURL:u
                                   completionHandler:^(NSURL *tmp, NSURLResponse *r, NSError *e) {
                                     NSInteger status = [(NSHTTPURLResponse *)r statusCode];
                                     NSError *err = e;
                                     NSURL *dir = [[NSURL fileURLWithPath:NSTemporaryDirectory()]
                                         URLByAppendingPathComponent:NSUUID.UUID.UUIDString];
                                     NSURL *file = [dir URLByAppendingPathComponent:@"Download.ipa"];
                                     BOOL ok =
                                         tmp && status == 200 &&
                                         [r.URL.scheme.lowercaseString isEqual:@"https"] &&
                                         [NSFileManager.defaultManager createDirectoryAtURL:dir
                                                                withIntermediateDirectories:YES
                                                                                 attributes:nil
                                                                                      error:&err] &&
                                         [NSFileManager.defaultManager moveItemAtURL:tmp
                                                                               toURL:file
                                                                               error:&err];
                                     dispatch_async(dispatch_get_main_queue(), ^{
                                       self.downloading = NO;
                                       if (!ok) {
                                         [self
                                             line:err.localizedDescription
                                                      ?: [NSString
                                                             stringWithFormat:@"Tải thất bại · HTTP %ld",
                                                                              (long)status]
                                             user:NO];
                                         return;
                                       }
                                       self.downloaded = file;
                                       [self line:@"Đã tải file tạm. Chọn Lưu vào Tệp để giữ lại."
                                             user:NO];
                                       if (!self.presentedViewController)
                                         [self offerIPA:file];
                                     });
                                   }] resume];
                             [session finishTasksAndInvalidate];
                           }]];
  if (self.downloaded)
    [a addAction:[UIAlertAction actionWithTitle:@"Mở bản vừa tải"
                                          style:0
                                        handler:^(UIAlertAction *x) {
                                          [self offerIPA:self.downloaded];
                                        }]];
  [self display:a];
}

- (void)actions {
  UIAlertController *a = [UIAlertController
      alertControllerWithTitle:@"GitHub Actions"
                       message:@"Chạy workflow_dispatch trên code đã push. Không gửi main.m. Có thể tốn "
                               @"phút CI. Token Actions: write chỉ dùng một lần."
                preferredStyle:1];
  for (NSString *v in @[ @"owner/repo", @"build.yml", @"branch hoặc tag", @"GitHub token" ])
    [a addTextFieldWithConfigurationHandler:^(UITextField *f) {
      f.placeholder = v;
      f.secureTextEntry = [v hasSuffix:@"token"];
      f.autocapitalizationType = 0;
      f.autocorrectionType = UITextAutocorrectionTypeNo;
    }];
  a.textFields[0].text = @"vetcuongje-boop/horizon-pocket-edition-ios";
  a.textFields[1].text = @"ios.yml";
  [a addAction:
          [UIAlertAction
              actionWithTitle:@"Xem trước"
                        style:0
                      handler:^(UIAlertAction *x) {
                        NSString *repo = a.textFields[0].text, *file = a.textFields[1].text,
                                 *ref = a.textFields[2].text, *token = a.textFields[3].text;
                        if (![[NSPredicate
                                predicateWithFormat:@"SELF MATCHES %@",
                                                    @"[A-Za-z0-9_-]+/[A-Za-z0-9_-][A-Za-z0-9_.-]*"]
                                evaluateWithObject:repo] ||
                            ![[NSPredicate
                                predicateWithFormat:@"SELF MATCHES %@", @"[A-Za-z0-9_.-]+[.]ya?ml"]
                                evaluateWithObject:file] ||
                            !ref.length || !token.length) {
                          [self notice:@"Thiếu repo, workflow YAML, ref hoặc token."];
                          return;
                        }
                        BOOL star = [repo isEqual:@"vetcuongje-boop/horizon-pocket-edition-ios"] &&
                                    [file isEqual:@"ios.yml"];
                        NSString *path =
                            [NSString stringWithFormat:@"%@/actions/workflows/%@", repo, file];
                        UIAlertController *b = [UIAlertController
                            alertControllerWithTitle:@"Chạy trên GitHub?"
                                             message:[NSString
                                                         stringWithFormat:
                                                             @"%@\nRef: %@ · %@", path, ref,
                                                             star ? @"deliver=true · shared-worlds-mods"
                                                                  : @"inputs mặc định"]
                                      preferredStyle:1];
                        [b addAction:
                                [UIAlertAction
                                    actionWithTitle:@"Chạy"
                                              style:0
                                            handler:^(UIAlertAction *y) {
                                              [self
                                                   post:[NSString
                                                            stringWithFormat:@"https://api.github.com/"
                                                                             @"repos/%@/dispatches",
                                                                             path]
                                                  token:token
                                                   body:star ? @{
                                                     @"ref" : ref,
                                                     @"inputs" : @{
                                                       @"deliver" : @"true",
                                                       @"edition" : @"shared-worlds-mods"
                                                     }
                                                   }
                                                             : @{@"ref" : ref}
                                                   done:^(NSInteger status, NSData *d, NSString *e) {
                                                     if (status < 200 || status >= 300) {
                                                       [self
                                                           notice:e
                                                                      ?: [NSString
                                                                             stringWithFormat:
                                                                                 @"GitHub HTTP %ld · "
                                                                                 @"kiểm tra quyền, ref "
                                                                                 @"và inputs bắt buộc.",
                                                                                 (long)status]];
                                                       return;
                                                     }
                                                     [self notice:@"Đã gửi yêu cầu. Xem kết quả trong "
                                                                  @"GitHub Actions."];
                                                     [UIApplication.sharedApplication
                                                                   openURL:
                                                                       [NSURL
                                                                           URLWithString:
                                                                               [@"https://github.com/"
                                                                                   stringByAppendingString:
                                                                                       path]]
                                                                   options:@{}
                                                         completionHandler:nil];
                                                   }];
                                            }]];
                        [self display:b];
                      }]];
  [self display:a];
}
@end
