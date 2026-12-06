//! `rustcn`: a port of shadcn/ui to GPUI.
//!
//! Every component is a builder: `Component::new()` followed by chainable setters
//! named like JSX attributes, so components work well with the `markup!` macro of
//! `rsmarkup`. Call [`init`] once at startup.

#[macro_use]
mod macros;

mod assets;
mod clamped_text;
mod components;
mod cover;
mod flip;
mod focus;
mod fonts;
mod hover;
mod icon;
mod oklch;
mod one_line;
mod overlay;
mod shimmer;
mod theme;

pub use assets::Assets;
pub use clamped_text::ClampedText;
pub use components::accordion::{Accordion, AccordionItem};
pub use components::alert::{Alert, AlertVariant};
pub use components::alert_dialog::{AlertDialog, AlertDialogMedia, AlertDialogSize};
pub use components::aspect_ratio::AspectRatio;
pub use components::attachment::{
    Attachment, AttachmentAction, AttachmentGroup, AttachmentMedia, AttachmentOrientation,
    AttachmentSize, AttachmentState,
};
pub use components::avatar::{Avatar, AvatarBadge, AvatarGroup, AvatarGroupCount, AvatarSize};
pub use components::badge::{Badge, BadgeVariant};
pub use components::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbPage,
    BreadcrumbSeparator,
};
pub use components::bubble::{
    Bubble, BubbleAlign, BubbleChild, BubbleContent, BubbleGroup, BubbleReactions, BubbleSide,
    BubbleVariant,
};
pub use components::button::{Button, ButtonSize, ButtonVariant};
pub use components::button_group::{
    ButtonGroup, ButtonGroupOrientation, ButtonGroupSeparator, ButtonGroupText,
};
pub use components::calendar::{
    Calendar, CalendarCaptionLayout, CalendarDay, CalendarMode, DateRange,
};
pub use components::card::{
    Card, CardAction, CardChild, CardContent, CardDescription, CardFooter, CardHeader,
    CardHeaderChild, CardSize, CardTitle,
};
pub use components::carousel::{
    Carousel, CarouselAlign, CarouselChild, CarouselContent, CarouselItem, CarouselNext,
    CarouselOrientation, CarouselPrevious,
};
pub use components::chart::{
    Area, AreaChart, AreaChartChild, Bar, BarChart, BarChartChild, CartesianGrid, ChartConfig,
    ChartConfigItem, ChartContainer, ChartContainerChild, ChartLegend, ChartLegendContent,
    ChartRow, ChartTooltip, ChartTooltipContent, ChartTooltipIndicator, ChartTooltipItem, XAxis,
};
pub use components::checkbox::Checkbox;
pub use components::code_block::{
    CodeBlock, CodeBlockActions, CodeBlockChild, CodeBlockContent, CodeBlockContentChild,
    CodeBlockCopyButton, CodeBlockFooter, CodeBlockHeader, CodeBlockHeaderChild, CodeBlockLine,
    CodeBlockLineVariant, CodeBlockSize, CodeBlockTitle, CodeBlockVariant,
};
pub use components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
pub use components::combobox::{
    Combobox, ComboboxChips, ComboboxContent, ComboboxEntry, ComboboxGroup, ComboboxInput,
    ComboboxItem, ComboboxLabel, ComboboxSeparator, ComboboxTrigger,
};
pub use components::command::{
    Command, CommandChild, CommandDialog, CommandEmpty, CommandEntry, CommandGroup, CommandInput,
    CommandItem, CommandItemChild, CommandList, CommandSeparator,
};
pub use components::context_menu::{
    ContextMenu, ContextMenuAlign, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuEntry,
    ContextMenuGroup, ContextMenuItem, ContextMenuItemVariant, ContextMenuLabel,
    ContextMenuRadioGroup, ContextMenuRadioItem, ContextMenuSeparator, ContextMenuSide,
    ContextMenuSub, ContextMenuSubTrigger,
};
pub use components::dialog::{Dialog, DialogFooter};
pub use components::drawer::{Drawer, DrawerFooter, DrawerSnapPoint, DrawerSwipeDirection};
pub use components::dropdown_menu::{
    DropdownMenu, DropdownMenuAlign, DropdownMenuCheckboxItem, DropdownMenuContent,
    DropdownMenuEntry, DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuSide, DropdownMenuSub, DropdownMenuSubTrigger,
};
pub use components::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
pub use components::field::{
    Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend,
    FieldLegendVariant, FieldOrientation, FieldSeparator, FieldSet, FieldTitle,
};
pub use components::hover_card::{HoverCard, HoverCardAlign, HoverCardSide};
pub use components::input::{Input, InputEvent, InputState, InputType};
pub use components::input_group::{
    InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize,
    InputGroupChild, InputGroupInput, InputGroupText, InputGroupTextarea,
};
pub use components::input_otp::{
    InputOtp, InputOtpChild, InputOtpEvent, InputOtpGroup, InputOtpPattern, InputOtpSeparator,
    InputOtpSlot, InputOtpState,
};
pub use components::item::{
    Item, ItemActions, ItemChild, ItemContent, ItemContentChild, ItemDescription, ItemFooter,
    ItemGroup, ItemGroupChild, ItemHeader, ItemMedia, ItemMediaVariant, ItemSeparator, ItemSize,
    ItemTitle, ItemVariant,
};
pub use components::kbd::{Kbd, KbdGroup};
pub use components::label::Label;
pub use components::link::Link;
pub use components::marker::{Marker, MarkerVariant};
pub use components::menubar::{
    Menubar, MenubarAlign, MenubarCheckboxItem, MenubarContent, MenubarEntry, MenubarGroup,
    MenubarItem, MenubarItemVariant, MenubarLabel, MenubarMenu, MenubarRadioGroup,
    MenubarRadioItem, MenubarSeparator, MenubarSide, MenubarSub, MenubarSubTrigger,
};
pub use components::message::{Message, MessageAlign, MessageGroup};
pub use components::message_scroller::{
    MessageScroller, MessageScrollerButton, MessageScrollerChild, MessageScrollerContent,
    MessageScrollerItem, MessageScrollerPosition, MessageScrollerScrollable, MessageScrollerState,
};
pub use components::native_select::{
    NativeSelect, NativeSelectChild, NativeSelectOptGroup, NativeSelectOption, NativeSelectSize,
};
pub use components::navigation_menu::{
    NavigationMenu, NavigationMenuAlign, NavigationMenuItem, NavigationMenuLink,
};
pub use components::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
    PaginationNext, PaginationPrevious,
};
pub use components::popover::{
    Popover, PopoverAlign, PopoverContent, PopoverDescription, PopoverHeader, PopoverSide,
    PopoverTitle,
};
pub use components::progress::Progress;
pub use components::questionnaire::{
    Questionnaire, QuestionnaireActions, QuestionnaireAnswers, QuestionnaireChoice,
    QuestionnaireChoices, QuestionnaireError, QuestionnaireEvent, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireItemStatus, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireProgress, QuestionnaireShortcuts, QuestionnaireSkip,
    QuestionnaireState, QuestionnaireSubmit,
};
pub use components::radio_group::{RadioGroup, RadioGroupItem};
pub use components::resizable::{
    ResizableChild, ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
};
pub use components::scroll_area::ScrollArea;
pub use components::select::{
    Select, SelectContent, SelectEntry, SelectGroup, SelectItem, SelectLabel, SelectSeparator,
    SelectSize, SelectTrigger,
};
pub use components::separator::{Separator, SeparatorOrientation};
pub use components::sheet::{Sheet, SheetFooter, SheetSide};
pub use components::sidebar::{
    Sidebar, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupAction,
    SidebarGroupContent, SidebarGroupLabel, SidebarHeader, SidebarInput, SidebarInset, SidebarMenu,
    SidebarMenuAction, SidebarMenuBadge, SidebarMenuButton, SidebarMenuButtonSize,
    SidebarMenuButtonVariant, SidebarMenuItem, SidebarMenuSkeleton, SidebarMenuSub,
    SidebarMenuSubButton, SidebarMenuSubButtonSize, SidebarMenuSubItem, SidebarProvider,
    SidebarRail, SidebarSeparator, SidebarSide, SidebarTrigger, SidebarVariant,
};
pub use components::skeleton::Skeleton;
pub use components::slider::{Slider, SliderOrientation};
pub use components::spinner::Spinner;
pub use components::switch::{Switch, SwitchSize};
pub use components::table::{
    Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};
pub use components::tabs::{
    Tabs, TabsChild, TabsContent, TabsList, TabsListVariant, TabsOrientation, TabsTrigger,
};
pub use components::textarea::{Textarea, TextareaEvent, TextareaState};
pub use components::toast::{Toast, ToastId, ToastKind, Toaster};
pub use components::toggle::{Toggle, ToggleSize, ToggleVariant};
pub use components::toggle_group::{ToggleGroup, ToggleGroupItem, ToggleGroupOrientation};
pub use components::tooltip::{Tooltip, TooltipAlign, TooltipSide};
pub use components::trace::{
    Trace, TraceCollapsible, TraceCollapsibleChild, TraceCollapsibleContent,
    TraceCollapsibleTrigger, TraceDescription, TraceIcon, TraceLine, TraceLineChild, TraceStatus,
    TraceTitle,
};
pub use components::typography::{Typography, TypographyVariant};
pub use cover::cover_image;
pub use icon::{Icon, IconName};
pub use shimmer::Shimmer;
pub use theme::{ActiveTheme, Theme, ThemeMode};

use gpui::App;

/// Everything needed to build UIs with `rustcn` in one import.
pub mod prelude {
    pub use crate::{
        Accordion, AccordionItem, ActiveTheme, Alert, AlertDialog, AlertDialogMedia,
        AlertDialogSize, AlertVariant, Area, AreaChart, AreaChartChild, AspectRatio, Attachment,
        AttachmentAction, AttachmentGroup, AttachmentMedia, AttachmentOrientation, AttachmentSize,
        AttachmentState, Avatar, AvatarBadge, AvatarGroup, AvatarGroupCount, AvatarSize, Badge,
        BadgeVariant, Bar, BarChart, BarChartChild, Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem,
        BreadcrumbLink, BreadcrumbPage, BreadcrumbSeparator, Bubble, BubbleAlign, BubbleChild,
        BubbleContent, BubbleGroup, BubbleReactions, BubbleSide, BubbleVariant, Button,
        ButtonGroup, ButtonGroupOrientation, ButtonGroupSeparator, ButtonGroupText, ButtonSize,
        ButtonVariant, Calendar, CalendarCaptionLayout, CalendarDay, CalendarMode, Card,
        CardAction, CardChild, CardContent, CardDescription, CardFooter, CardHeader,
        CardHeaderChild, CardSize, CardTitle, Carousel, CarouselAlign, CarouselChild,
        CarouselContent, CarouselItem, CarouselNext, CarouselOrientation, CarouselPrevious,
        CartesianGrid, ChartConfig, ChartConfigItem, ChartContainer, ChartContainerChild,
        ChartLegend, ChartLegendContent, ChartRow, ChartTooltip, ChartTooltipContent,
        ChartTooltipIndicator, ChartTooltipItem, Checkbox, ClampedText, CodeBlock,
        CodeBlockActions, CodeBlockChild, CodeBlockContent, CodeBlockContentChild,
        CodeBlockCopyButton, CodeBlockFooter, CodeBlockHeader, CodeBlockHeaderChild, CodeBlockLine,
        CodeBlockLineVariant, CodeBlockSize, CodeBlockTitle, CodeBlockVariant, Collapsible,
        CollapsibleContent, CollapsibleTrigger, Combobox, ComboboxChips, ComboboxContent,
        ComboboxEntry, ComboboxGroup, ComboboxInput, ComboboxItem, ComboboxLabel,
        ComboboxSeparator, ComboboxTrigger, Command, CommandChild, CommandDialog, CommandEmpty,
        CommandEntry, CommandGroup, CommandInput, CommandItem, CommandItemChild, CommandList,
        CommandSeparator, ContextMenu, ContextMenuAlign, ContextMenuCheckboxItem,
        ContextMenuContent, ContextMenuEntry, ContextMenuGroup, ContextMenuItem,
        ContextMenuItemVariant, ContextMenuLabel, ContextMenuRadioGroup, ContextMenuRadioItem,
        ContextMenuSeparator, ContextMenuSide, ContextMenuSub, ContextMenuSubTrigger, DateRange,
        Dialog, DialogFooter, Drawer, DrawerFooter, DrawerSnapPoint, DrawerSwipeDirection,
        DropdownMenu, DropdownMenuAlign, DropdownMenuCheckboxItem, DropdownMenuContent,
        DropdownMenuEntry, DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant,
        DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
        DropdownMenuSide, DropdownMenuSub, DropdownMenuSubTrigger, Empty, EmptyContent,
        EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle, Field,
        FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend,
        FieldLegendVariant, FieldOrientation, FieldSeparator, FieldSet, FieldTitle, HoverCard,
        HoverCardAlign, HoverCardSide, Icon, IconName, Input, InputEvent, InputGroup,
        InputGroupAddon, InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize,
        InputGroupChild, InputGroupInput, InputGroupText, InputGroupTextarea, InputOtp,
        InputOtpChild, InputOtpEvent, InputOtpGroup, InputOtpPattern, InputOtpSeparator,
        InputOtpSlot, InputOtpState, InputState, InputType, Item, ItemActions, ItemChild,
        ItemContent, ItemContentChild, ItemDescription, ItemFooter, ItemGroup, ItemGroupChild,
        ItemHeader, ItemMedia, ItemMediaVariant, ItemSeparator, ItemSize, ItemTitle, ItemVariant,
        Kbd, KbdGroup, Label, Link, Marker, MarkerVariant, Menubar, MenubarAlign,
        MenubarCheckboxItem, MenubarContent, MenubarEntry, MenubarGroup, MenubarItem,
        MenubarItemVariant, MenubarLabel, MenubarMenu, MenubarRadioGroup, MenubarRadioItem,
        MenubarSeparator, MenubarSide, MenubarSub, MenubarSubTrigger, Message, MessageAlign,
        MessageGroup, MessageScroller, MessageScrollerButton, MessageScrollerChild,
        MessageScrollerContent, MessageScrollerItem, MessageScrollerPosition,
        MessageScrollerScrollable, MessageScrollerState, NativeSelect, NativeSelectChild,
        NativeSelectOptGroup, NativeSelectOption, NativeSelectSize, NavigationMenu,
        NavigationMenuAlign, NavigationMenuItem, NavigationMenuLink, Pagination, PaginationContent,
        PaginationEllipsis, PaginationItem, PaginationLink, PaginationNext, PaginationPrevious,
        Popover, PopoverAlign, PopoverContent, PopoverDescription, PopoverHeader, PopoverSide,
        PopoverTitle, Progress, Questionnaire, QuestionnaireActions, QuestionnaireAnswers,
        QuestionnaireChoice, QuestionnaireChoices, QuestionnaireError, QuestionnaireEvent,
        QuestionnaireInput, QuestionnaireItem, QuestionnaireItemDefinition,
        QuestionnaireItemStatus, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
        QuestionnaireShortcuts, QuestionnaireSkip, QuestionnaireState, QuestionnaireSubmit,
        RadioGroup, RadioGroupItem, ResizableChild, ResizableHandle, ResizableOrientation,
        ResizablePanel, ResizablePanelGroup, ScrollArea, Select, SelectContent, SelectEntry,
        SelectGroup, SelectItem, SelectLabel, SelectSeparator, SelectSize, SelectTrigger,
        Separator, SeparatorOrientation, Sheet, SheetFooter, SheetSide, Shimmer, Sidebar,
        SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupAction,
        SidebarGroupContent, SidebarGroupLabel, SidebarHeader, SidebarInput, SidebarInset,
        SidebarMenu, SidebarMenuAction, SidebarMenuBadge, SidebarMenuButton, SidebarMenuButtonSize,
        SidebarMenuButtonVariant, SidebarMenuItem, SidebarMenuSkeleton, SidebarMenuSub,
        SidebarMenuSubButton, SidebarMenuSubButtonSize, SidebarMenuSubItem, SidebarProvider,
        SidebarRail, SidebarSeparator, SidebarSide, SidebarTrigger, SidebarVariant, Skeleton,
        Slider, SliderOrientation, Spinner, Switch, SwitchSize, Table, TableBody, TableCell,
        TableFooter, TableHead, TableHeader, TableRow, Tabs, TabsChild, TabsContent, TabsList,
        TabsListVariant, TabsOrientation, TabsTrigger, Textarea, TextareaEvent, TextareaState,
        Theme, ThemeMode, Toast, ToastId, ToastKind, Toaster, Toggle, ToggleGroup, ToggleGroupItem,
        ToggleGroupOrientation, ToggleSize, ToggleVariant, Tooltip, TooltipAlign, TooltipSide,
        Trace, TraceCollapsible, TraceCollapsibleChild, TraceCollapsibleContent,
        TraceCollapsibleTrigger, TraceDescription, TraceIcon, TraceLine, TraceLineChild,
        TraceStatus, TraceTitle, Typography, TypographyVariant, XAxis, cover_image,
    };
}

/// Installs the light theme, registers the Geist fonts of [`Theme::font_sans`] and
/// [`Theme::font_mono`], and registers the key bindings used by [`AlertDialog`],
/// [`Carousel`], [`Combobox`], [`Command`], [`ContextMenu`], [`Dialog`], [`Drawer`],
/// [`DropdownMenu`], [`Input`], [`InputOtp`], [`Menubar`], [`NativeSelect`], [`Popover`],
/// [`Select`], [`Sheet`], [`Sidebar`] and [`Textarea`], and the focus keys of [`Accordion`], [`Button`],
/// [`Checkbox`], [`RadioGroup`], [`Slider`], [`Switch`], [`Tabs`], [`Toggle`] and
/// [`ToggleGroup`].
pub fn init(cx: &mut App) {
    cx.set_global(Theme::light());
    fonts::register(cx).ok();
    components::alert_dialog::bind_keys(cx);
    components::carousel::bind_keys(cx);
    components::combobox::bind_keys(cx);
    components::command::bind_keys(cx);
    components::dialog::bind_keys(cx);
    components::drawer::bind_keys(cx);
    components::dropdown_menu::bind_keys(cx);
    components::input::bind_keys(cx);
    components::input_otp::bind_keys(cx);
    components::native_select::bind_keys(cx);
    components::popover::bind_keys(cx);
    components::select::bind_keys(cx);
    components::sheet::bind_keys(cx);
    components::sidebar::bind_keys(cx);
    components::textarea::bind_keys(cx);
    focus::bind_keys(cx);
}
