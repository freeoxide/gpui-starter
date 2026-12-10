//! Inline-token composer shared by the Input and Textarea sections (upstream
//! `input_tokens` story). Element IDs carry the host slug to stay unique.

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Selectable as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    checkbox::Checkbox,
    h_flex,
    input::{
        InlineToken, InlineTokenClickEvent, InlineTokenContext, InlineTokenError,
        InlineTokenHoverEvent, Input, InputContent, InputEvent, InputGroup, InputGroupAddon,
        InputGroupAddonAlignment as Align, InputGroupButton, InputGroupInput, InputGroupTextarea,
        InputState, InputToken, Textarea, TextareaState,
    },
    v_flex,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _, rems,
};

/// What a token refers to, recovered from the prefix of its ID.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reference {
    Command,
    Image,
    Skill,
    Person,
}

impl Reference {
    const ALL: [Self; 4] = [Self::Command, Self::Image, Self::Skill, Self::Person];

    fn of(token: &InlineToken) -> Option<Self> {
        let (prefix, _) = token.id().split_once(':')?;
        Self::ALL
            .into_iter()
            .find(|reference| reference.prefix() == prefix)
    }

    fn prefix(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Image => "image",
            Self::Skill => "skill",
            Self::Person => "person",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Command => IconName::SquareTerminal,
            Self::Image => IconName::Image,
            Self::Skill => IconName::Sparkles,
            Self::Person => IconName::AtSign,
        }
    }

    /// The button that inserts a sample of this reference.
    fn action(self) -> (&'static str, &'static str) {
        match self {
            Self::Command => ("insert-command", "Insert command"),
            Self::Image => ("insert-image", "Attach image"),
            Self::Skill => ("insert-skill", "Insert skill"),
            Self::Person => ("insert-person", "Mention someone"),
        }
    }

    /// The sample the composer inserts. A real application resolves this from
    /// a picker or completion; the ID is what it looks up later.
    fn sample(self) -> InlineToken {
        match self {
            Self::Command => InlineToken::new("command:commit-pr", "/commit-pr"),
            Self::Image => InlineToken::new("image:1", "[Image 1]").with_label("Image 1"),
            Self::Skill => InlineToken::new("skill:gpui-kit", "$gpui-kit").with_label("gpui-kit"),
            Self::Person => InlineToken::new("person:alice", "@alice").with_label("Alice"),
        }
    }
}

/// Build content from prose, attaching each sample token at its first
/// occurrence so the byte ranges never drift from the text.
fn content(text: &str, references: &[Reference]) -> InputContent {
    references
        .iter()
        .fold(InputContent::new(text), |content, reference| {
            let token = reference.sample();
            let start = text
                .find(token.text().as_ref())
                .expect("sample is in the text");
            content
                .with_token(start..start + token.text().len(), token)
                .expect("samples do not overlap")
        })
}

fn describe(content: &InputContent) -> String {
    content
        .tokens()
        .iter()
        .map(|span| format!("{} {:?}", span.token().id(), span.range()))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) struct TokenComposer {
    slug: &'static str,
    state: State,
    saved: InputContent,
    readonly: bool,
    disabled: bool,
    status: SharedString,
    _subscription: Subscription,
}

#[derive(Clone)]
enum State {
    Input(Entity<InputState>),
    Textarea(Entity<TextareaState>),
}

macro_rules! dispatch {
    ($state:expr, |$input:ident| $body:expr) => {
        match $state {
            State::Input($input) => $body,
            State::Textarea($input) => $body,
        }
    };
}

impl TokenComposer {
    pub(crate) fn new(
        slug: &'static str,
        multiline: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| {
            let (state, saved) = if multiline {
                let state = cx.new(|cx| TextareaState::new(window, cx).auto_grow(2, 6));
                let saved = content(
                    "/commit-pr for the token composer, then ask @alice to review [Image 1] \
                     against $gpui-kit 🙂\nSelect part of a reference, delete it, and undo.",
                    &Reference::ALL,
                );
                (State::Textarea(state), saved)
            } else {
                let state = cx.new(|cx| InputState::new(window, cx));
                let saved = content(
                    "Ask @alice to review [Image 1] 🙂",
                    &[Reference::Person, Reference::Image],
                );
                (State::Input(state), saved)
            };
            dispatch!(&state, |input| input.update(cx, |input, cx| input
                .set_value(saved.clone(), window, cx)));
            let subscription = dispatch!(&state, |input| cx.subscribe(
                input,
                |_, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                }
            ));
            Self {
                slug,
                state,
                saved,
                readonly: false,
                disabled: false,
                status: SharedString::default(),
                _subscription: subscription,
            }
        })
    }

    fn content(&self, cx: &App) -> InputContent {
        dispatch!(&self.state, |input| input.read(cx).content())
    }

    /// Insert a reference the way a picker would: separated from the
    /// surrounding words, with the caret ready for the next one.
    fn insert(&mut self, reference: Reference, window: &mut Window, cx: &mut Context<Self>) {
        let result = dispatch!(&self.state, |input| input.update(cx, |input, cx| {
            let start = input.selected_range().start;
            let text = input.value();
            if text[..start].ends_with(|c: char| !c.is_whitespace()) {
                // insert() touches only the active cursor; replace() would
                // delete every extra cursor's selection in a multiline field.
                input.insert(" ", window, cx);
            }
            input.replace_with_token(reference.sample(), window, cx)?;
            input.insert(" ", window, cx);
            input.focus(window, cx);
            Ok::<_, InlineTokenError>(())
        }));
        if let Err(error) = result {
            self.status = error.to_string().into();
        }
        cx.notify();
    }

    fn open(&mut self, event: &InlineTokenClickEvent, cx: &mut Context<Self>) {
        let token = event.token();
        self.status = match Reference::of(token) {
            Some(Reference::Command) => format!("Would run {}", token.text()),
            Some(Reference::Image) => format!("Would preview {}", token.label()),
            Some(Reference::Skill) => format!("Would open the {} skill", token.label()),
            Some(Reference::Person) => format!("Would open {}'s profile", token.label()),
            None => format!("Unknown reference {}", token.id()),
        }
        .into();
        cx.notify();
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let content = self.content(cx);
        self.status = format!(
            "Sent {:?} with {} references",
            content.text().trim(),
            content.tokens().len()
        )
        .into();
        cx.notify();
    }

    fn token(token: &InlineTokenContext) -> InputToken {
        let reference = Reference::of(token.token());
        InputToken::new(token).when_some(reference, |element, reference| {
            element.icon(reference.icon())
        })
    }

    fn id(&self, suffix: &'static str) -> SharedString {
        SharedString::from(format!("{}-{}", self.slug, suffix))
    }

    fn insert_button(&self, reference: Reference, cx: &Context<Self>) -> InputGroupButton {
        let (suffix, label) = reference.action();
        InputGroupButton::new(self.id(suffix))
            .icon(reference.icon())
            .accessibility_label(label)
            .tooltip(label)
            .disabled(self.readonly)
            .on_click(cx.listener(move |this, _, window, cx| this.insert(reference, window, cx)))
    }

    fn send_button(&self, cx: &Context<Self>) -> InputGroupButton {
        InputGroupButton::new(self.id("send-message"))
            .primary()
            .label("Send")
            .on_click(cx.listener(|this, _, _, cx| this.send(cx)))
    }

    fn composer(&self, cx: &Context<Self>) -> InputGroup {
        let inserts = Reference::ALL
            .into_iter()
            .map(|reference| self.insert_button(reference, cx));
        let open = cx.listener(|this, event: &InlineTokenClickEvent, _, cx| this.open(event, cx));
        match &self.state {
            State::Input(input) => InputGroup::new(self.id("token-composer"))
                .input(
                    InputGroupInput::new(input)
                        .aria_label("Message")
                        .token(|token, _, _| Self::token(token))
                        .on_token_click(open),
                )
                .addon(
                    InputGroupAddon::new(self.id("composer-actions"))
                        .align(Align::InlineEnd)
                        .children(inserts)
                        .child(self.send_button(cx)),
                ),
            State::Textarea(input) => InputGroup::new(self.id("token-composer"))
                .input(
                    InputGroupTextarea::new(input)
                        .aria_label("Message")
                        .token(|token, _, _| Self::token(token))
                        .on_token_click(open),
                )
                .addon(
                    InputGroupAddon::new(self.id("composer-actions"))
                        .align(Align::BlockEnd)
                        .children(inserts)
                        .child(self.send_button(cx).ml_auto()),
                ),
        }
        .readonly(self.readonly)
        .disabled(self.disabled)
    }

    fn readout(&self, cx: &Context<Self>) -> impl IntoElement {
        let content = self.content(cx);
        let row = |label: &'static str, value: String| {
            h_flex()
                .items_start()
                .gap_3()
                .child(
                    div()
                        .flex_shrink_0()
                        .w(rems(5.5))
                        .text_color(cx.theme().muted_foreground)
                        .child(label),
                )
                .child(div().min_w_0().flex_1().child(value))
        };
        v_flex()
            .w_full()
            .gap_1()
            .text_sm()
            .child(row("Text", content.text().to_string()))
            .child(row("References", describe(&content)))
            .when(!self.status.is_empty(), |this| {
                this.child(row("Status", self.status.to_string()))
            })
    }
}

impl Render for TokenComposer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_4()
            .child(self.composer(cx))
            .child(
                h_flex()
                    .gap_6()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new(self.id("save-draft"))
                                    .outline()
                                    .small()
                                    .label("Save draft")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.saved = this.content(cx);
                                        this.status = "Draft saved".into();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new(self.id("restore-draft"))
                                    .outline()
                                    .small()
                                    .label("Restore draft")
                                    .disabled(self.readonly || self.disabled)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let saved = this.saved.clone();
                                        dispatch!(&this.state, |input| input
                                            .update(cx, |input, cx| input
                                                .set_value(saved, window, cx)));
                                        this.status = "Draft restored".into();
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_4()
                            .child(
                                Checkbox::new(self.id("tokens-readonly"))
                                    .small()
                                    .label("Readonly")
                                    .checked(self.readonly)
                                    .on_click(cx.listener(|this, value, _, cx| {
                                        this.readonly = *value;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Checkbox::new(self.id("tokens-disabled"))
                                    .small()
                                    .label("Disabled")
                                    .checked(self.disabled)
                                    .on_click(cx.listener(|this, value, _, cx| {
                                        this.disabled = *value;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(self.readout(cx))
            .child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .text_sm()
                    .child(
                        div()
                            .text_color(cx.theme().muted_foreground)
                            .child("Standalone labels"),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .items_center()
                            .child(
                                div().id(self.id("standalone-command")).child(
                                    InputToken::label("command:commit-pr")
                                        .icon(IconName::SquareTerminal),
                                ),
                            )
                            .child(
                                div().id(self.id("standalone-skill")).child(
                                    InputToken::label("skill:gpui-kit")
                                        .icon(IconName::Sparkles)
                                        .selected(true),
                                ),
                            )
                            .child(
                                div().id(self.id("standalone-person")).child(
                                    InputToken::label("person:alice")
                                        .icon(IconName::AtSign)
                                        .disabled(true),
                                ),
                            ),
                    )
                    .child(
                        div().text_color(cx.theme().muted_foreground).child(
                            "Outside an input, these draw the same chip as its inline tokens.",
                        ),
                    ),
            )
    }
}

pub(crate) struct TokenHover {
    state: State,
    status: SharedString,
}

impl TokenHover {
    pub(crate) fn new(multiline: bool, window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let (state, initial) = if multiline {
                (
                    State::Textarea(cx.new(|cx| TextareaState::new(window, cx).auto_grow(2, 4))),
                    content(
                        "Ping @alice about [Image 1] 🙂\nThen run /commit-pr with $gpui-kit \
                         before standup.",
                        &Reference::ALL,
                    ),
                )
            } else {
                (
                    State::Input(cx.new(|cx| InputState::new(window, cx))),
                    content(
                        "Ping @alice about [Image 1] 🙂",
                        &[Reference::Person, Reference::Image],
                    ),
                )
            };
            dispatch!(&state, |input| input
                .update(cx, |input, cx| input.set_value(initial, window, cx)));
            Self {
                state,
                status: SharedString::default(),
            }
        })
    }

    fn hover(&mut self, event: &InlineTokenHoverEvent, cx: &mut Context<Self>) {
        self.status = if event.is_hovered() {
            format!("Hovering {} ({})", event.token().text(), event.token().id()).into()
        } else {
            SharedString::default()
        };
        cx.notify();
    }
}

impl Render for TokenHover {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let on_hover =
            cx.listener(|this, event: &InlineTokenHoverEvent, _, cx| this.hover(event, cx));
        let field = match &self.state {
            State::Input(input) => Input::new(input)
                .aria_label("Message")
                .on_token_hover(on_hover)
                .into_any_element(),
            State::Textarea(input) => Textarea::new(input)
                .aria_label("Message")
                .on_token_hover(on_hover)
                .into_any_element(),
        };
        v_flex()
            .w_full()
            .gap_2()
            .child(field)
            .when(!self.status.is_empty(), |this| {
                this.child(div().text_sm().child(self.status.clone()))
            })
    }
}
