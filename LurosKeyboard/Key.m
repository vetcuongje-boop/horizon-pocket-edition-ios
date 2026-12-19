#import <UIKit/UIKit.h>
#ifdef HOST
@interface LurosApp:UIResponder<UIApplicationDelegate>
@property(strong,nonatomic) UIWindow *window;
@end
@implementation LurosApp
-(BOOL)application:(UIApplication*)app didFinishLaunchingWithOptions:(NSDictionary*)o {
 self.window=[[UIWindow alloc]initWithFrame:UIScreen.mainScreen.bounds];UIViewController *v=[UIViewController new];self.window.rootViewController=v;
 v.view.backgroundColor=[UIColor colorWithRed:.09 green:.08 blue:.12 alpha:1];
 UIStackView *stack=[UIStackView new];stack.axis=UILayoutConstraintAxisVertical;stack.spacing=16;stack.translatesAutoresizingMaskIntoConstraints=NO;[v.view addSubview:stack];
 UILayoutGuide *safe=v.view.safeAreaLayoutGuide;
 [NSLayoutConstraint activateConstraints:@[[stack.leadingAnchor constraintEqualToAnchor:safe.leadingAnchor constant:22],[stack.trailingAnchor constraintEqualToAnchor:safe.trailingAnchor constant:-22],[stack.topAnchor constraintEqualToAnchor:safe.topAnchor constant:28]]];
 for(NSString *line in @[@"LUROS   /   02",@"Bàn phím tiếng Việt",@"Cài đặt → Cài đặt chung → Bàn phím → Các bàn phím → Thêm bàn phím mới → Luros.\n\nChạm ô bên dưới, giữ 🌐 rồi chọn Luros."]){
    UILabel *l=[UILabel new];l.numberOfLines=0;l.text=line;l.textColor=[line hasPrefix:@"LUROS"]?[UIColor colorWithRed:.72 green:.75 blue:1 alpha:1]:UIColor.whiteColor;l.font=[line hasPrefix:@"Bàn"]?[UIFont boldSystemFontOfSize:29]:[UIFont systemFontOfSize:15];[stack addArrangedSubview:l];
 }
 UITextField *t=[UITextField new];t.overrideUserInterfaceStyle=UIUserInterfaceStyleDark;t.placeholder=@"Gõ thử: tieengs Vieetj";t.backgroundColor=[UIColor colorWithWhite:1 alpha:.1];t.layer.cornerRadius=16;t.leftView=[[UIView alloc]initWithFrame:CGRectMake(0,0,14,1)];t.leftViewMode=UITextFieldViewModeAlways;[t.heightAnchor constraintEqualToConstant:58].active=YES;[stack addArrangedSubview:t];
 UILabel *info=[UILabel new];info.text=@"Chỉ cần quyền đầy đủ khi lưu clipboard hoặc gửi bản nháp đến MyMemory để dịch. Không gửi thông tin riêng tư.";info.numberOfLines=0;info.font=[UIFont systemFontOfSize:14];info.textColor=[UIColor colorWithWhite:1 alpha:.65];[stack addArrangedSubview:info];
 [self.window makeKeyAndVisible];return YES;
}
@end
int main(int argc,char **argv){@autoreleasepool{return UIApplicationMain(argc,argv,nil,@"LurosApp");}}
#else
@interface LKButton:UIButton
@end
@implementation LKButton
-(BOOL)pointInside:(CGPoint)p withEvent:(UIEvent*)event{return CGRectContainsPoint(CGRectInset(self.bounds,-2,-3),p);}
-(void)setHighlighted:(BOOL)on{[super setHighlighted:on];self.alpha=on?.62:1;self.transform=on?CGAffineTransformMakeScale(.96,.96):CGAffineTransformIdentity;}
@end
#ifdef TWEAK
#import "Tweak.h"
@interface LurosKeys:LKAdapter
#else
extern int NSExtensionMain(int, char **);
int main(int argc,char **argv){return NSExtensionMain(argc,argv);}
@interface LurosKeys:UIInputViewController
#endif
@end
@implementation LurosKeys {
 NSTimer *repeat;
 NSUInteger serial; BOOL valid; BOOL light,shift,symbols,english,translate,reverse;
 NSInteger page,side;
 NSString *draft,*result;
 UIView *board;
 NSURLSessionDataTask *task;
}
-(void)viewDidLoad{[super viewDidLoad];shift=YES;draft=@"";light=[NSUserDefaults.standardUserDefaults boolForKey:@"vn.lvc38.luros.day"];
 NSLayoutConstraint *h=[self.view.heightAnchor constraintEqualToConstant:264];h.priority=999;h.active=YES;}
-(void)viewWillAppear:(BOOL)animated{[super viewWillAppear:animated];[self.view setNeedsLayout];}
-(void)viewDidLayoutSubviews{[super viewDidLayoutSubviews];if(!board||!CGSizeEqualToSize(board.bounds.size,self.view.bounds.size))[self drawKeys];}
-(void)viewWillDisappear:(BOOL)a{[super viewWillDisappear:a];[repeat invalidate];[task cancel];task=nil;draft=@"";result=nil;translate=NO;page=0;[board removeFromSuperview];board=nil;}
-(UIColor*)ink{return light?UIColor.blackColor:UIColor.whiteColor;}
-(UIButton*)key:(NSString*)s rect:(CGRect)f style:(int)style {
 UIButton *b=[LKButton buttonWithType:UIButtonTypeCustom];b.frame=CGRectInset(f,2,3);b.accessibilityIdentifier=s;
 b.titleLabel.font=[UIFont systemFontOfSize:s.length==1?23:14 weight:s.length==1?UIFontWeightRegular:UIFontWeightMedium];b.titleLabel.adjustsFontSizeToFitWidth=YES;[b setTitleColor:self.ink forState:0];b.tintColor=self.ink;
 if([s hasPrefix:@"#"]&&s.length>1)[b setImage:[UIImage systemImageNamed:[s substringFromIndex:1]] forState:0];else [b setTitle:s forState:0];
 if(style)b.backgroundColor=light?UIColor.whiteColor:[UIColor colorWithRed:.28 green:.25 blue:.31 alpha:1];
 if(style==2)b.backgroundColor=light?[UIColor colorWithRed:.87 green:.89 blue:.98 alpha:1]:[UIColor colorWithWhite:.34 alpha:1];
 if(style==3){b.backgroundColor=[UIColor colorWithRed:.76 green:.81 blue:1 alpha:1];b.tintColor=UIColor.blackColor;}
 b.layer.cornerCurve=kCACornerCurveContinuous;b.layer.cornerRadius=style==3?18:7;
 if(style){b.layer.shadowColor=UIColor.blackColor.CGColor;b.layer.shadowOffset=CGSizeMake(0,1);b.layer.shadowRadius=0;b.layer.shadowOpacity=.24;}
 if([s isEqual:@"#delete.left"])[b addGestureRecognizer:[[UILongPressGestureRecognizer alloc]initWithTarget:self action:@selector(erase:)]];
 [b addTarget:self action:@selector(tap:) forControlEvents:UIControlEventTouchUpInside];[board addSubview:b];return b;
}
-(void)erase:(UILongPressGestureRecognizer*)g{
 if(g.state==UIGestureRecognizerStateChanged)return;
 [repeat invalidate];repeat=nil;
 if(g.state!=UIGestureRecognizerStateBegan||translate)return;
 __weak typeof(self) weak=self;
 repeat=[NSTimer scheduledTimerWithTimeInterval:.085 repeats:YES block:^(NSTimer *t){if(!weak.view.window){[t invalidate];return;}[weak.textDocumentProxy deleteBackward];}];
}
-(void)hold:(UILongPressGestureRecognizer*)g{if(g.state==UIGestureRecognizerStateBegan)[self type:g.view.accessibilityValue];}
-(void)drawKeys{
 [board removeFromSuperview];board=[[UIView alloc]initWithFrame:self.view.bounds];[self.view addSubview:board];
 board.backgroundColor=light?[UIColor colorWithRed:.93 green:.93 blue:.97 alpha:1]:[UIColor colorWithRed:.115 green:.10 blue:.14 alpha:1];
 CGFloat W=board.bounds.size.width,H=board.bounds.size.height;if(W<100||H<100)return;
 CGFloat w=side?W*.82:W,x=side==2?W-w:0,r=(H-46)/4,u=w/10;
 if(side){CGFloat a=side==1?w:0;[self key:@"#arrow.up.left.and.arrow.down.right" rect:CGRectMake(a,55,W-w,48) style:0];[self key:@"#arrow.left.arrow.right" rect:CGRectMake(a,125,W-w,48) style:0];}
 NSArray *tools=@[@"#chevron.left",@"#face.smiling",@"Dịch",@"#doc.on.clipboard",@"#gearshape.fill",@"#ellipsis",@"#keyboard.chevron.compact.down"];
 if(translate)tools=@[@"#chevron.left",reverse?@"EN → VI":@"VI → EN",@"Gửi MyMemory",@"Chèn"];
 for(int i=0;i<tools.count;i++){
    UIButton *tool=[self key:tools[i] rect:CGRectMake(x+i*w/tools.count,0,w/tools.count,44) style:0];
    if(!translate && ((page==1&&i==5)||(page==2&&i==3)||(page==3&&i==1)||(!page&&!i))){tool.bounds=CGRectMake(0,0,34,34);tool.layer.cornerRadius=17;tool.backgroundColor=[self.ink colorWithAlphaComponent:.12];}
 }
 if(page==1){NSArray *names=@[@"Giao diện",@"Một tay",@"Con trỏ",@"Bộ nhớ tạm",@"Dịch",@"Ngôn ngữ"];
 NSArray *icons=@[@"paintpalette.fill",@"hand.raised.fill",@"character.cursor.ibeam",@"doc.on.clipboard",@"character.book.closed",@"globe"];
 for(int i=0;i<6;i++){CGFloat a=x+(i%3)*w/3,y=46+2*r*(i/3);UIButton *b=[self key:names[i] rect:CGRectMake(a,y,w/3,2*r) style:0];b.contentVerticalAlignment=UIControlContentVerticalAlignmentBottom;
 UIButton *icon=[self key:[@"#" stringByAppendingString:icons[i]] rect:CGRectMake(a+w/6-29,y+4,58,58) style:2];icon.userInteractionEnabled=NO;}return;}
 if(page==2){[self key:@"+ Lưu văn bản" rect:CGRectMake(x,46,w*.6,r) style:1];[self key:@"Xoá hết" rect:CGRectMake(x+w*.6,46,w*.4,r) style:1];
 NSArray *items=[NSUserDefaults.standardUserDefaults arrayForKey:@"vn.lvc38.luros.clips"];for(int i=0;i<MIN(items.count,6);i++){UIButton *b=[self key:@"Dán" rect:CGRectMake(x+i%2*w/2,46+r*(1+i/2),w/2,r) style:1];[b setTitle:items[i] forState:0];b.tag=i;b.titleLabel.lineBreakMode=NSLineBreakByTruncatingTail;}return;}
 if(page==3){NSArray *a=@[@"😀",@"😂",@"🥰",@"😭",@"🤣",@"😎",@"😍",@"🙃",@"🔥",@"👍",@"❤️",@"🎉",@"😅",@"🤔",@"😆",@"🙏"];for(int i=0;i<a.count;i++)[self key:a[i] rect:CGRectMake(x+i%4*w/4,46+i/4*r,w/4,r) style:1];return;}
 if(page==4){[self key:@"←" rect:CGRectMake(x,90,w/2,60) style:1];[self key:@"→" rect:CGRectMake(x+w/2,90,w/2,60) style:1];return;}
 CGFloat y=46;if(translate){UILabel *l=[[UILabel alloc]initWithFrame:CGRectMake(x+8,y,w-16,34)];l.textColor=self.ink;l.text=result?: (draft.length?draft:@"Nhập bản nháp để dịch…");l.adjustsFontSizeToFitWidth=YES;[board addSubview:l];y+=34;r=(H-y)/4;}
 NSArray *rows=symbols?@[@"1234567890",@"@#$%&-+()",@"!?/:;\"'"]:@[@"qwertyuiop",@"asdfghjkl",@"zxcvbnm"];
 for(int j=0;j<3;j++){NSString *row=rows[j];for(int i=0;i<row.length;i++){NSString *s=[row substringWithRange:NSMakeRange(i,1)];UIButton *b=[self key:shift?s.uppercaseString:s rect:CGRectMake(x+(i+(10-row.length)*.5)*u,y+j*r,u,r) style:1];
 if(!j&&!symbols){UILabel *l=[[UILabel alloc]initWithFrame:CGRectMake(b.bounds.size.width-10,0,10,13)];l.text=[NSString stringWithFormat:@"%d",(i+1)%10];l.font=[UIFont boldSystemFontOfSize:9];l.textColor=self.ink;[b addSubview:l];b.accessibilityValue=l.text;[b addGestureRecognizer:[[UILongPressGestureRecognizer alloc]initWithTarget:self action:@selector(hold:)]];}}}
 [self key:shift?@"#shift.fill":@"#shift" rect:CGRectMake(x,y+2*r,u*1.5,r) style:1];[self key:@"#delete.left" rect:CGRectMake(x+8.5*u,y+2*r,1.5*u,r) style:1];
 NSArray *bottom=@[symbols?@"ABC":@"?123",@",",@"#globe",english?@"English":@"Tiếng Việt",@".",@"#return"];
 CGFloat widths[]={1.5,1,1,4,1,1.5};for(int i=0;i<6;i++){[self key:bottom[i] rect:CGRectMake(x,y+3*r,u*widths[i],r) style:i==5?3:i?1:2];x+=u*widths[i];}
}
-(void)sendDraft{
 valid=NO;NSUInteger ticket=++serial; if(!self.hasFullAccess){result=@"Cần bật truy cập đầy đủ";return;}if(!draft.length||[draft lengthOfBytesUsingEncoding:NSUTF8StringEncoding]>500){result=@"Nhập 1–500 byte";return;}
 [task cancel];NSURLComponents *c=[NSURLComponents componentsWithString:@"https://api.mymemory.translated.net/get"];c.queryItems=@[[NSURLQueryItem queryItemWithName:@"q" value:draft],[NSURLQueryItem queryItemWithName:@"langpair" value:reverse?@"en|vi":@"vi|en"]];
 result=@"Đang dịch…";NSURLSession *session=[NSURLSession sessionWithConfiguration:NSURLSessionConfiguration.ephemeralSessionConfiguration];
 __weak typeof(self) weak=self;task=[session dataTaskWithURL:c.URL completionHandler:^(NSData *d,NSURLResponse *r,NSError *e){if(e.code==NSURLErrorCancelled)return;id obj=d?[NSJSONSerialization JSONObjectWithData:d options:0 error:nil]:nil;
 dispatch_async(dispatch_get_main_queue(),^{LurosKeys *k=weak;if(!k||!k->translate||!k->task||ticket!=k->serial)return;id data=[obj isKindOfClass:NSDictionary.class]?obj[@"responseData"]:nil;id text=[data isKindOfClass:NSDictionary.class]?data[@"translatedText"]:nil;
 k->valid=[text isKindOfClass:NSString.class]&&[obj[@"responseStatus"] integerValue]==200;k->result=k->valid?text:@"Không dịch được";k->task=nil;[k drawKeys];});}];[task resume];[session finishTasksAndInvalidate];
}
-(void)type:(NSString*)s{
 [task cancel];task=nil;result=nil;NSString *before=translate?draft:self.textDocumentProxy.documentContextBeforeInput;
 NSString *word=[before componentsSeparatedByCharactersInSet:NSCharacterSet.whitespaceAndNewlineCharacterSet].lastObject;
 NSInteger count=0;
 if(!english&&!symbols&&word.length&&word.length<40&&s.length==1){
 NSString *k=s.lowercaseString;NSString *last=[word substringFromIndex:word.length-1];NSString *key=[last.lowercaseString stringByAppendingString:k];
 NSString *v=@{@"aa":@"â",@"aw":@"ă",@"ee":@"ê",@"oo":@"ô",@"ow":@"ơ",@"uw":@"ư",@"dd":@"đ"}[key];
 if(v){count=1;s=[last isEqual:last.uppercaseString]?v.uppercaseString:v;}
 else {NSString *mark=@{@"s":@"\u0301",@"f":@"\u0300",@"r":@"\u0309",@"x":@"\u0303",@"j":@"\u0323"}[k];
 if(mark){NSRange a=[word.lowercaseString rangeOfCharacterFromSet:[NSCharacterSet characterSetWithCharactersInString:@"ăâêôơ"] options:NSBackwardsSearch];if(a.location==NSNotFound)a=[word.lowercaseString rangeOfCharacterFromSet:[NSCharacterSet characterSetWithCharactersInString:@"aeiouyư"] options:NSBackwardsSearch];
 if(a.location!=NSNotFound){NSString *tail=[word substringFromIndex:a.location];if([tail rangeOfCharacterFromSet:NSCharacterSet.letterCharacterSet.invertedSet].location==NSNotFound){count=tail.length;s=[[tail stringByReplacingCharactersInRange:NSMakeRange(1,0) withString:mark] precomposedStringWithCanonicalMapping];}}}}
 }
 if(translate)draft=[[draft substringToIndex:draft.length-count] stringByAppendingString:s];else{while(count-->0)[self.textDocumentProxy deleteBackward];[self.textDocumentProxy insertText:s];}
 if(shift){shift=NO;[self drawKeys];}else if(translate)[self drawKeys];
}
-(void)tap:(UIButton*)b{
 NSString *s=b.accessibilityIdentifier;NSUserDefaults *p=NSUserDefaults.standardUserDefaults;
 #define IS(x) [s isEqual:@x]
 if(IS("#keyboard.chevron.compact.down")){
#ifdef TWEAK
 [self.field resignFirstResponder];
#else
 [self dismissKeyboard];
#endif
 return;}
 if(IS("#globe")){[self advanceToNextInputMode];return;}
 if(IS("#chevron.left")){page=(page||translate)?0:1;translate=NO;[task cancel];task=nil;result=nil;}
 else if(IS("#gearshape.fill")||IS("#ellipsis"))page=1;
 else if(IS("Giao diện")){light=!light;[p setBool:light forKey:@"vn.lvc38.luros.day"];page=0;}
 else if(IS("Một tay")||IS("#arrow.up.left.and.arrow.down.right")){side=side?0:1;page=0;}
 else if(IS("#arrow.left.arrow.right"))side=3-side;
 else if(IS("Con trỏ"))page=4;
 else if(IS("←")||IS("→"))[self.textDocumentProxy adjustTextPositionByCharacterOffset:IS("←")?-1:1];
 else if(IS("Ngôn ngữ")){english=!english;page=0;}
 else if(IS("#face.smiling"))page=3;
 else if(IS("#doc.on.clipboard")||IS("Bộ nhớ tạm"))page=2;
 else if(IS("+ Lưu văn bản")){NSString *v=self.hasFullAccess?UIPasteboard.generalPasteboard.string:nil;if(!v.length||v.length>2048){[b setTitle:@"Kiểm tra quyền / chữ" forState:0];return;}NSMutableArray *clips=[[p arrayForKey:@"vn.lvc38.luros.clips"]mutableCopy]?:[NSMutableArray array];[clips removeObject:v];[clips insertObject:v atIndex:0];if(clips.count>6)[clips removeLastObject];[p setObject:clips forKey:@"vn.lvc38.luros.clips"];}
 else if(IS("Xoá hết"))[p removeObjectForKey:@"vn.lvc38.luros.clips"];
 else if(IS("Dán")){[self.textDocumentProxy insertText:b.currentTitle];page=0;}
 else if(IS("Dịch")){translate=YES;page=0;}
 else if(IS("EN → VI")||IS("VI → EN")){reverse=!reverse;result=nil;[task cancel];task=nil;}
 else if(IS("Gửi MyMemory"))[self sendDraft];
 else if(IS("Chèn")){if(valid&&result.length){[self.textDocumentProxy insertText:result];draft=@"";result=nil;translate=NO;}}
 else if(IS("ABC")||IS("?123"))symbols=!symbols;
 else if(IS("#shift")||IS("#shift.fill"))shift=!shift;
 else if(IS("#delete.left")){if(translate){[task cancel];task=nil;result=nil;if(draft.length)draft=[draft substringToIndex:[draft rangeOfComposedCharacterSequenceAtIndex:draft.length-1].location];}else [self.textDocumentProxy deleteBackward];}
 else {[self type:IS("#return")?@"\n":(IS("Tiếng Việt")||IS("English"))?@" ":s];return;}
 [self drawKeys];
}
@end
#endif

#ifdef TWEAK
#import "Attach.h"
#endif
