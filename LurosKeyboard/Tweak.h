#import <objc/runtime.h>
typedef UIResponder<UITextInput> LKField;
static char ownerKey;
static BOOL allowed(LKField *field){
 if(!field || field.secureTextEntry || !field.isFirstResponder)return NO;
 for(NSString *type in @[UITextContentTypePassword,UITextContentTypeNewPassword,UITextContentTypeOneTimeCode,UITextContentTypeCreditCardNumber])if([type isEqual:field.textContentType])return NO;
 return field.keyboardType==UIKeyboardTypeDefault||field.keyboardType==UIKeyboardTypeTwitter;
}
@interface LKAdapter:UIViewController
@property(nonatomic,weak) LKField *field;
@end
@implementation LKAdapter
-(BOOL)hasFullAccess{return allowed(_field);}
-(LKAdapter*)textDocumentProxy{return self;}
-(NSString*)documentContextBeforeInput{
 LKField *f=_field;if(!allowed(f)||!f.selectedTextRange.empty)return @"";
 UITextPosition *end=f.selectedTextRange.start;if(!end)return @"";
 UITextPosition *start=[f positionFromPosition:end offset:-40]?:f.beginningOfDocument;
 return [f textInRange:[f textRangeFromPosition:start toPosition:end]]?:@"";
}
-(void)insertText:(NSString*)s{if(allowed(_field))[_field insertText:s];}
-(void)deleteBackward{if(allowed(_field))[_field deleteBackward];}
-(void)adjustTextPositionByCharacterOffset:(NSInteger)n{
 if(!allowed(_field))return;UITextPosition *p=[_field positionFromPosition:_field.selectedTextRange.start offset:n];if(p)_field.selectedTextRange=[_field textRangeFromPosition:p toPosition:p];
}
-(void)advanceToNextInputMode{
 LKField *f=_field;if(!f)return;[(id)f setInputView:nil];[f reloadInputViews];objc_setAssociatedObject(f,&ownerKey,nil,OBJC_ASSOCIATION_RETAIN_NONATOMIC);
}
@end
