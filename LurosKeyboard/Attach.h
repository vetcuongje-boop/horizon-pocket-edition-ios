static void detach(LKField *field){
 LurosKeys *k=objc_getAssociatedObject(field,&ownerKey);if(!k)return;
 [k viewWillDisappear:NO];if(field.inputView==k.view)[(id)field setInputView:nil];
 objc_setAssociatedObject(field,&ownerKey,nil,OBJC_ASSOCIATION_RETAIN_NONATOMIC);
}
static void attach(LKField *field){
 if(!allowed(field)||field.inputView||![field respondsToSelector:@selector(setInputView:)])return;
 LurosKeys *k=[LurosKeys new];k.field=field;
 objc_setAssociatedObject(field,&ownerKey,k,OBJC_ASSOCIATION_RETAIN_NONATOMIC);
 k.view.frame=CGRectMake(0,0,UIScreen.mainScreen.bounds.size.width,264);k.view.autoresizingMask=UIViewAutoresizingFlexibleWidth;
 [k drawKeys];[(id)field setInputView:k.view];[field reloadInputViews];
}
__attribute__((constructor))static void LKStart(void){dispatch_async(dispatch_get_main_queue(),^{
 NSNotificationCenter *nc=NSNotificationCenter.defaultCenter;
 for(NSString *name in @[UITextFieldTextDidBeginEditingNotification,UITextViewTextDidBeginEditingNotification,UITextFieldTextDidEndEditingNotification,UITextViewTextDidEndEditingNotification]){
 [nc addObserverForName:name object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *n){
 if(![n.object isKindOfClass:UITextField.class]&&![n.object isKindOfClass:UITextView.class])return;
 if([n.name containsString:@"DidEnd"])detach(n.object);else dispatch_async(dispatch_get_main_queue(),^{attach(n.object);});
 }];}
});}
