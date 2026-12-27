//! Ant Design Mobile components for Native Shell.
//!
//! One Rust nshm: the same components are called from Rust apps and imported
//! by TSX apps as `nsh-antd-mobile`. Behavior and accessibility come from
//! `nsh/base`; this crate owns antd-mobile's look and tokens, measured from
//! `ant-design-mobile` v5.43 (`theme-default.less`, `theme-dark.less` and each
//! component's `.less`).

pub mod button;
pub mod data_entry;
pub mod datetime;
pub mod display;
pub mod extra;
pub mod layout;
pub mod list;
pub mod navigation;
pub mod overlay;
pub mod panel;
pub mod tokens;

pub use button::{
    Button, ButtonColor, ButtonEvent, ButtonFill, ButtonGroup, ButtonGroupProps, ButtonProps,
    ButtonShape, ButtonSize,
};
pub use data_entry::{
    Checkbox, CheckboxEvent, CheckboxProps, Form, FormItem, FormItemProps, FormLayout, FormProps,
    Input, InputEvent, InputProps, Picker, PickerEvent, PickerOption, PickerProps, Radio,
    RadioProps, Rate, RateEvent, RateProps, SearchBar, SearchBarEvent, SearchBarProps, Selector,
    SelectorEvent, SelectorOption, SelectorProps, Slider, SliderProps, Stepper, StepperEvent,
    StepperProps, Switch, SwitchEvent, SwitchProps, TextArea, TextAreaProps,
};
pub use datetime::{
    Calendar, CalendarEvent, CalendarProps, DatePicker, DatePickerEvent, DatePickerProps,
    TimePicker, TimePickerEvent, TimePickerProps,
};
pub use display::{
    Avatar, AvatarProps, Badge, BadgeProps, Card, CardProps, DotLoading, DotLoadingProps, Ellipsis,
    EllipsisProps, Empty, EmptyProps, ErrorBlock, ErrorBlockProps, ErrorBlockStatus, Image,
    ImageFit, ImageProps, NoticeBar, NoticeBarColor, NoticeBarProps, ProgressBar, ProgressBarProps,
    ProgressCircle, ProgressCircleProps, Skeleton, SkeletonProps, SpinLoading, SpinLoadingProps,
    Tag, TagColor, TagFill, TagProps, WaterMark, WaterMarkProps,
};
pub use extra::{
    ImageUploader, ImageUploaderEvent, ImageUploaderProps, IndexBar, IndexBarEvent, IndexBarItem,
    IndexBarProps, NumberKeyboard, NumberKeyboardEvent, NumberKeyboardProps, PasscodeInput,
    PasscodeInputEvent, PasscodeInputProps, Popover, PopoverAction, PopoverEvent, PopoverProps,
    Result, ResultProps, ResultStatus, Segmented, SegmentedEvent, SegmentedOption, SegmentedProps,
    UploadFile,
};
pub use layout::{
    Divider, DividerContentPosition, DividerProps, Footer, FooterChip, FooterProps, Grid, GridItem,
    GridItemProps, GridProps, SafeArea, SafeAreaPosition, SafeAreaProps, Space, SpaceAlign,
    SpaceDirection, SpaceJustify, SpaceProps,
};
pub use list::{
    CheckList, CheckListEvent, CheckListItem, CheckListProps, List, ListItem, ListItemEvent,
    ListItemProps, ListMode, ListProps,
};
pub use navigation::{
    Dropdown, DropdownEvent, DropdownItem, DropdownOption, DropdownProps, ImageViewer,
    ImageViewerEvent, ImageViewerProps, InfiniteScroll, InfiniteScrollEvent, InfiniteScrollProps,
    NavBar, NavBarEvent, NavBarProps, PageIndicator, PageIndicatorProps, PullToRefresh,
    PullToRefreshProps, SideBar, SideBarEvent, SideBarItem, SideBarProps, Swiper, SwiperEvent,
    SwiperProps, TabBar, TabBarEvent, TabBarItem, TabBarProps, TabItem, Tabs, TabsEvent, TabsProps,
};
pub use overlay::{
    ActionSheet, ActionSheetAction, ActionSheetEvent, ActionSheetProps, CenterPopup,
    CenterPopupEvent, CenterPopupProps, DialogHost, DialogHostProps, DialogOptions, Mask,
    MaskEvent, MaskProps, Modal, ModalEvent, ModalProps, Popup, PopupEvent, PopupPosition,
    PopupProps, ToastHost, ToastHostProps, ToastIcon, ToastOptions, dialog, toast,
};
pub use panel::{
    Collapse, CollapsePanel, CollapsePanelEvent, CollapsePanelProps, CollapseProps, StepItem,
    Steps, StepsDirection, StepsProps,
};
pub use tokens as theme;

use nsh_core::prelude::*;

#[native_module("nsh-antd-mobile")]
fn native(registry: &mut Registry) {
    // Buttons
    registry.register::<Button>();
    registry.register::<ButtonGroup>();

    // Layout
    registry.register::<Divider>();
    registry.register::<Space>();
    registry.register::<Grid>();
    registry.register::<GridItem>();
    registry.register::<SafeArea>();
    registry.register::<Footer>();

    // Data display
    registry.register::<Avatar>();
    registry.register::<Badge>();
    registry.register::<Tag>();
    registry.register::<Card>();
    registry.register::<Image>();
    registry.register::<Empty>();
    registry.register::<ErrorBlock>();
    registry.register::<Skeleton>();
    registry.register::<NoticeBar>();
    registry.register::<ProgressBar>();
    registry.register::<ProgressCircle>();
    registry.register::<SpinLoading>();
    registry.register::<DotLoading>();
    registry.register::<Ellipsis>();
    registry.register::<WaterMark>();

    // List
    registry.register::<List>();
    registry.register::<ListItem>();
    registry.register::<CheckList>();

    // Data entry
    registry.register::<Input>();
    registry.register::<TextArea>();
    registry.register::<SearchBar>();
    registry.register::<Checkbox>();
    registry.register::<Radio>();
    registry.register::<Switch>();
    registry.register::<Stepper>();
    registry.register::<Slider>();
    registry.register::<Rate>();
    registry.register::<Selector>();
    registry.register::<Form>();
    registry.register::<FormItem>();
    registry.register::<Picker>();

    // Date & time
    registry.register::<DatePicker>();
    registry.register::<TimePicker>();
    registry.register::<Calendar>();

    // Navigation
    registry.register::<NavBar>();
    registry.register::<TabBar>();
    registry.register::<Tabs>();
    registry.register::<SideBar>();
    registry.register::<PageIndicator>();
    registry.register::<Swiper>();
    registry.register::<ImageViewer>();
    registry.register::<PullToRefresh>();
    registry.register::<InfiniteScroll>();
    registry.register::<Dropdown>();

    // Extra surfaces
    registry.register::<Popover>();
    registry.register::<Segmented>();
    registry.register::<Result>();
    registry.register::<ImageUploader>();
    registry.register::<NumberKeyboard>();
    registry.register::<PasscodeInput>();
    registry.register::<IndexBar>();

    // Panels
    registry.register::<Collapse>();
    registry.register::<CollapsePanel>();
    registry.register::<Steps>();

    // Overlays & feedback
    registry.register::<Mask>();
    registry.register::<Popup>();
    registry.register::<CenterPopup>();
    registry.register::<Modal>();
    registry.register::<ActionSheet>();
    registry.register::<DialogHost>();
    registry.register::<ToastHost>();
    registry.module::<dialog>();
    registry.module::<toast>();
}
