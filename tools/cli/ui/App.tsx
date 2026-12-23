import { effect, Image, type JSX, mount, Scroll, signal, Text, untracked, View } from "nsh";
import { Application, Window } from "nsh/desktop";
import {
  Generator,
  NativeButton,
  NativeCheckbox,
  NativeSegmented,
  NativeTextField,
} from "gpui-starter/native";
import { createForm } from "nsh-form";

const PRESETS = [
  { id: "minimal", label: "Minimal" },
  { id: "standard", label: "Standard" },
  { id: "full", label: "Full" },
] as const;

const BANNER_ROWS = [
  "  ███████  ████████  ███   ███  ███",
  " ███   ██  ███   ██  ███   ███  ███",
  " ███       ████████  ███   ███  ███",
  " ███ ████  ███       ███   ███  ███",
  "███  ███   ███       ███   ███  ███",
  " ███████   ███        ███████   ███",
] as const;

const BANNER_COLORS = [
  "#F0F8FF",
  "#D4F0FF",
  "#B3DEFF",
  "#91BBFF",
  "#7B9BFF",
  "#6F7FFF",
] as const;

const VERSION = "0.1.1";
const TAGLINE = "Desktop apps in Rust with GPUI";
const WEBSITE = "gpui-starter.freeoxide.com";

const launch = Generator.launch();

type Progress =
  | { step: "editing" }
  | { step: "working" }
  | { step: "done"; path: string }
  | { step: "failed"; message: string };

const progress = signal<Progress>({ step: "editing" });
const working = () => progress().step === "working";

const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error));
const errorOf = (message: string) => message || undefined;

const form = createForm(() => ({
  defaultValues: {
    name: launch.name,
    parent: launch.parent,
    appId: launch.appId,
    icon: launch.icon,
    preset: launch.preset,
    requested: launch.requested,
  },
  listeners: {
    onChange: () => {
      if (!working()) progress.set({ step: "editing" });
    },
  },
  onSubmit: async ({ value }) => {
    progress.set({ step: "working" });
    try {
      progress.set({ step: "done", path: await Generator.create(value) });
    } catch (error) {
      progress.set({ step: "failed", message: messageOf(error) });
    }
  },
}));

const values = form.useStore((state) => state.values);
const canSubmit = form.useStore((state) => state.canSubmit);
const inspection = () => Generator.inspect(values());

const nameError = (name: string) => errorOf(Generator.nameError(name, form.state.values.parent));
const appIdError = (appId: string) => errorOf(Generator.appIdError(appId));
const modulesError = (requested: string[]) => errorOf(Generator.modulesError(requested));

const firstError = (errors: readonly unknown[]) => {
  const found = errors.find(Boolean);
  return found ? String(found) : "";
};

async function chooseFolder() {
  const path = await Generator.chooseFolder();
  if (!path) return;
  form.setFieldValue("parent", path);
  form.validateField("name", "change");
}

async function chooseIcon() {
  const path = await Generator.chooseIcon();
  if (path) form.setFieldValue("icon", path);
}

function choosePreset(event: { index: number }) {
  const preset = PRESETS[event.index];
  if (!preset) return;
  form.setFieldValue("preset", preset.id);
  form.setFieldValue("requested", Generator.presetModules(preset.id));
}

function Separator(props: { vertical?: boolean }) {
  return (
    <View
      class={props.vertical ? "w-px self-stretch bg-neutral-300 dark:bg-neutral-700" : "h-px w-full bg-neutral-300 dark:bg-neutral-700"}
    />
  );
}

function PixelBanner() {
  return (
    <View class="flex-row items-end justify-between bg-[#07090F] px-6 py-4">
      <View class="gap-2">
        <View>
          <Each of={BANNER_ROWS.map((text, index) => ({ text, color: BANNER_COLORS[index] }))} key={(row) => row.color}>
            {(row) => (
              <View class="flex-row">
                <Each
                  of={Array.from(row().text).map((ch, col) => ({ col, filled: ch !== " " }))}
                  key={(cell) => String(cell.col)}
                >
                  {(cell) => (
                    <View
                      style={{
                        width: 6,
                        height: 6,
                        backgroundColor: cell().filled ? row().color : "transparent",
                      }}
                    />
                  )}
                </Each>
              </View>
            )}
          </Each>
        </View>
        <View class="flex-row items-center gap-2">
          <Text class="text-[12px] font-medium text-[#9ED2FF]">{`v${VERSION}`}</Text>
          <Text class="text-[12px] text-[#8C94A6]">{`· ${TAGLINE}`}</Text>
          <Text class="text-[12px] text-[#7B9BFF]">{WEBSITE}</Text>
        </View>
      </View>
      <View class="rounded bg-[#AEDBFF] px-2.5 py-1">
        <Text class="text-[12px] font-bold text-[#0C101A]">
          {launch.existing ? "gpui-starter edit" : "gpui-starter init"}
        </Text>
      </View>
    </View>
  );
}

function RailStep(props: { last?: boolean; children?: JSX.Element }) {
  return (
    <View class="flex-row gap-3">
      <View class="items-center pt-0.5">
        <Text class="text-[12px] font-bold text-[#6AE094]">◇</Text>
        <If when={!props.last}>
          <View class="mt-1 w-px flex-1 bg-[#5A6276]" />
        </If>
      </View>
      <View class="min-w-0 flex-1 pb-4">{props.children}</View>
    </View>
  );
}

function Label(props: { children: string }) {
  return <Text class="text-[13px] font-medium text-neutral-900 dark:text-neutral-100">{props.children}</Text>;
}

function Hint(props: { children: string; right?: boolean }) {
  return (
    <Text class={props.right ? "min-w-0 flex-1 text-right text-[12px] text-neutral-500 dark:text-neutral-400" : "text-[12px] text-neutral-500 dark:text-neutral-400"}>
      {props.children}
    </Text>
  );
}

function ErrorText(props: { message: string }) {
  return (
    <If when={props.message !== ""}>
      <Text class="text-[12px] text-red-600 dark:text-red-400">{props.message}</Text>
    </If>
  );
}

function ProjectName() {
  return (
    <form.Field name="name" validators={{ onChange: ({ value }) => nameError(value) }}>
      {(field) => (
        <View class="gap-1.5">
          <Label>Project name</Label>
          <NativeTextField
            value={field().state.value}
            label="Project name"
            onChange={(event) => field().handleChange(event.text)}
            onBlur={() => field().handleBlur()}
          />
          <ErrorText message={firstError(field().state.meta.errors)} />
        </View>
      )}
    </form.Field>
  );
}

function Location() {
  return (
    <View class="gap-1.5">
      <Label>Location</Label>
      <View class="flex-row items-center gap-2">
        <Text class="min-w-0 flex-1 text-[12px] text-neutral-500 dark:text-neutral-400">
          {inspection().projectDir || values().parent}
        </Text>
        <NativeButton title="Choose…" label="Choose folder" onPress={chooseFolder} />
      </View>
    </View>
  );
}

function BundleId() {
  return (
    <form.Field name="appId" validators={{ onChange: ({ value }) => appIdError(value) }}>
      {(field) => (
        <View class="gap-1.5">
          <Label>Bundle ID</Label>
          <NativeTextField
            value={field().state.value}
            placeholder={inspection().defaultAppId}
            label="Bundle ID"
            onChange={(event) => field().handleChange(event.text)}
            onBlur={() => field().handleBlur()}
          />
          <ErrorText message={firstError(field().state.meta.errors)} />
        </View>
      )}
    </form.Field>
  );
}

function AppIcon() {
  return (
    <form.Field
      name="icon"
      validators={{ onChangeAsync: async ({ value }) => errorOf(await Generator.iconError(value)) }}
    >
      {(field) => {
        const path = () => field().state.value;
        const error = () => firstError(field().state.meta.errors);
        return (
          <View class="gap-1.5">
            <Label>App icon</Label>
            <View class="flex-row items-center gap-2">
              <If when={path() !== "" && error() === ""}>
                <Image src={path()} class="size-7" />
              </If>
              <Text class="min-w-0 flex-1 text-[12px] text-neutral-500 dark:text-neutral-400">
                {path().split(/[\\/]/).pop() || "Default icon"}
              </Text>
              <If when={path() !== ""}>
                <NativeButton title="Clear" label="Clear icon" onPress={() => field().handleChange("")} />
              </If>
              <NativeButton title="Choose…" label="Choose icon" onPress={chooseIcon} />
            </View>
            <ErrorText message={error()} />
            <Hint>Optional. One square SVG or PNG makes the macOS, Windows and Linux icons.</Hint>
          </View>
        );
      }}
    </form.Field>
  );
}

function Presets() {
  const selected = () => PRESETS.findIndex((preset) => preset.id === values().preset);
  return (
    <View class="gap-1.5">
      <Label>Preset</Label>
      <NativeSegmented
        items={PRESETS.map((preset) => preset.label)}
        selected={selected()}
        onChange={choosePreset}
      />
    </View>
  );
}

function ModuleRow(props: { id: string; label: string; experimental: boolean }) {
  const chosen = () => values().requested.includes(props.id);
  const neededBy = () => inspection().automatic.find((module) => module.id === props.id)?.neededBy;
  const note = () => {
    const needed = neededBy();
    if (needed) return `needed by ${needed}`;
    return props.experimental ? "experimental" : "";
  };
  const toggle = (event: { checked: boolean }) => {
    const others = values().requested.filter((id) => id !== props.id);
    form.setFieldValue("requested", event.checked ? [...others, props.id] : others);
  };
  return (
    <View class="flex-row items-center gap-3">
      <NativeCheckbox
        title={props.label}
        checked={chosen() || neededBy() !== undefined}
        disabled={neededBy() !== undefined}
        onChange={toggle}
      />
      <If when={note() !== ""}>
        <Hint right>{note()}</Hint>
      </If>
    </View>
  );
}

function Modules() {
  return (
    <form.Field name="requested" validators={{ onChange: ({ value }) => modulesError(value) }}>
      {(field) => (
        <View class="min-h-0 flex-1">
          <View class="px-5 pt-3">
            <ErrorText message={firstError(field().state.meta.errors)} />
          </View>
          <Scroll class="min-h-0 flex-1" contentClass="gap-5 p-5">
            <Each of={launch.sections} key={(section) => section.title}>
              {(section) => (
                <View class="gap-2">
                  <Text class="text-[12px] font-semibold text-neutral-500 dark:text-neutral-400">
                    {section().title}
                  </Text>
                  <View class="gap-1.5">
                    <Each of={section().modules} key={(module) => module.id}>
                      {(module) => (
                        <ModuleRow
                          id={module().id}
                          label={module().label}
                          experimental={module().experimental}
                        />
                      )}
                    </Each>
                  </View>
                </View>
              )}
            </Each>
            <Hint>{`Always included: ${launch.alwaysIncluded}`}</Hint>
          </Scroll>
        </View>
      )}
    </form.Field>
  );
}

function Status() {
  const donePath = () => {
    const now = progress();
    return now.step === "done" ? now.path : "";
  };
  const failure = () => {
    const now = progress();
    return now.step === "failed" ? now.message : "";
  };
  const summary = () => {
    if (working()) return "Writing files";
    if (donePath() !== "") return `Saved to ${donePath()}. Next: cargo run`;
    return `${inspection().moduleCount} modules`;
  };
  return (
    <View class="min-w-0 flex-1 flex-row items-center gap-3">
      <View class="min-w-0 flex-1">
        <If when={failure() !== ""} else={<Hint>{summary()}</Hint>}>
          <ErrorText message={failure()} />
        </If>
      </View>
      <If when={donePath() !== ""}>
        <NativeButton title="Show in folder" onPress={() => Generator.reveal(donePath())} />
      </If>
    </View>
  );
}

function App() {
  effect(() => {
    untracked(() => void form.validateAllFields("change"));
  });
  return (
    <View class="flex-1 bg-neutral-50 dark:bg-neutral-900">
      <PixelBanner />
      <Separator />
      <View class="min-h-0 flex-1 flex-row">
        <If when={!launch.existing}>
          <Scroll class="w-[360px] flex-none" contentClass="p-5">
            <RailStep>
              <ProjectName />
            </RailStep>
            <RailStep>
              <Location />
            </RailStep>
            <RailStep>
              <BundleId />
            </RailStep>
            <RailStep>
              <AppIcon />
            </RailStep>
            <RailStep last>
              <Presets />
            </RailStep>
          </Scroll>
          <Separator vertical />
        </If>
        <Modules />
      </View>
      <Separator />
      <View class="flex-row items-center gap-3 px-5 py-3">
        <Status />
        <NativeButton
          title={working() ? "Writing…" : launch.existing ? "Apply changes" : "Create project"}
          primary
          disabled={working() || !canSubmit()}
          onPress={() => void form.handleSubmit()}
        />
      </View>
    </View>
  );
}

Application.setQuitMode("lastWindowClosed");

mount(() => (
  <Window
    id="main"
    title={launch.existing ? `Modules in ${launch.name}` : "New GPUI project"}
    defaultSize={{ width: 920, height: 680 }}
    minSize={{ width: 720, height: 520 }}
  >
    <App />
  </Window>
));
