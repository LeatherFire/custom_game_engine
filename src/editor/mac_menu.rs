//! AppKit, winit'in ana menüsünü kurduktan sonra çalışır. Menü tıklaması
//! editöre doğrudan girmez. Komutu ana döngü bir sonraki geçişte tüketir.
use super::{dock::Tab, panel::OptionKey, theme::Lang};
use objc2::{
    ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability, rc::Retained, sel,
};
use objc2_app_kit::{NSApplication, NSEventModifierFlags as Mods, NSMenu, NSMenuItem};
use objc2_foundation::{MainThreadMarker, NSObject, NSString};
use std::{cell::RefCell, collections::VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Projects,
    NewProject,
    Open,
    Save,
    Undo,
    Redo,
    AddBox,
    AddSphere,
    AddPointLight,
    AddSpotLight,
    Duplicate,
    Delete,
    Ground,
    Revert,
    Reset,
    Restart,
    Play,
    Pause,
    Hide,
    Toggle(OptionKey),
    Tab(Tab),
    ResetLayout,
    Settings,
    Share,
    Help,
    Language(Lang),
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct State {
    pub lang: Lang,
    pub projects: bool,
    pub source: bool,
    pub busy: bool,
    pub paused: bool,
    pub visible: bool,
    pub flags: [bool; OptionKey::ALL.len()],
    pub frame_gen_supported: bool,
    pub tabs: [bool; 6],
    pub can_save: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub can_add: bool,
    pub typing: bool,
    pub editable: bool,
    pub editing: bool,
}

impl Command {
    fn label(self, s: State) -> &'static str {
        use Command::*;
        let l = s.lang;
        match self {
            Projects => l.t("Proje merkezi", "Project Center"),
            NewProject => l.t("Yeni proje…", "New Project…"),
            Open if s.projects => l.t("Proje aç…", "Open Project…"),
            Open => l.t("Sahne Aç…", "Open Scene…"),
            Save if s.source => l.t("Kodu Kaydet", "Save Code"),
            Save => l.t("Sahneyi Kaydet", "Save Scene"),
            Undo => l.t("Geri Al", "Undo"),
            Redo => l.t("Yinele", "Redo"),
            AddBox => l.t("Küp Ekle", "Add Cube"),
            AddSphere => l.t("Küre Ekle", "Add Sphere"),
            AddPointLight => l.t("Nokta Işık Ekle", "Add Point Light"),
            AddSpotLight => l.t("Spot Işık Ekle", "Add Spot Light"),
            Duplicate => l.t("Çoğalt", "Duplicate"),
            Delete => l.t("Sil", "Delete"),
            Ground => l.t("Zemine Oturt", "Snap to Ground"),
            Revert => l.t("Nesneyi Sıfırla", "Reset Transform"),
            Reset => l.t("Kamerayı Sıfırla", "Reset Camera"),
            Restart => l.t("Yeniden Başlat", "Restart"),
            Play if s.editing => l.t("Oynat", "Play"),
            Play => l.t("Durdur", "Stop"),
            Pause if s.paused => l.t("Devam Et", "Resume"),
            Pause => l.t("Duraklat", "Pause"),
            Hide if s.visible => l.t("Panelleri Gizle", "Hide Panels"),
            Hide => l.t("Panelleri Göster", "Show Panels"),
            Toggle(key) => key.label(l).0,
            Tab(tab) => tab.name(l),
            Settings => l.t("Editör Ayarları…", "Editor Settings…"),
            Share => l.t("Yerel MCP Bağlantısı…", "Local MCP Connection…"),
            ResetLayout => l.t("Düzeni Sıfırla", "Reset Layout"),
            Help => l.t("Luma Editor Yardımı", "Luma Editor Help"),
            Language(Lang::Tr) => "Türkçe",
            Language(Lang::En) => "English",
        }
    }

    fn enabled(self, s: State) -> bool {
        if s.projects && s.source {
            return matches!(self, Self::Language(_))
                || (self == Self::Save && s.can_save)
                || (self == Self::Projects && !s.busy);
        }
        if s.projects {
            return matches!(self, Self::Language(_))
                || (!s.busy && matches!(self, Self::Open | Self::Projects | Self::NewProject));
        }
        match self {
            Self::Save => s.can_save,
            Self::Undo => s.can_undo && !s.typing,
            Self::Redo => s.can_redo && !s.typing,
            Self::AddBox | Self::AddSphere | Self::AddPointLight | Self::AddSpotLight => s.can_add,
            Self::Duplicate | Self::Delete => s.editable && !s.typing,
            Self::Ground | Self::Revert => s.editable,
            Self::Pause => !s.editing,
            Self::Toggle(OptionKey::FrameGen) => s.frame_gen_supported,
            _ => true,
        }
    }

    fn checked(self, s: State) -> bool {
        match self {
            Self::Toggle(key) => s.flags[key as usize],
            Self::Tab(tab) => s.visible && s.tabs[tab as usize],
            Self::Language(lang) => s.lang == lang,
            _ => false,
        }
    }

    fn key(self, typing: bool) -> &'static str {
        match self {
            Self::Settings => ",",
            Self::Projects => "P",
            Self::NewProject => "n",
            Self::Open => "o",
            Self::Save => "s",
            // Metin odağında ⌘Z, ⇧⌘Z, ⌘D ve ⌘⌫ egui'ye ulaşmalı.
            Self::Undo if !typing => "z",
            Self::Redo if !typing => "Z",
            Self::Duplicate if !typing => "d",
            Self::Delete if !typing => "\u{8}",
            Self::Restart => "r",
            Self::Play => "\r",
            Self::Help => "?",
            _ => "",
        }
    }
}

declare_class!(
    struct Target;
    unsafe impl ClassType for Target {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "LumaEditorMenuTarget";
    }

    impl DeclaredClass for Target {
        type Ivars = RefCell<VecDeque<usize>>;
    }

    unsafe impl Target {
        #[method(lumaEditorCommand:)]
        fn enqueue(&self, sender: &NSMenuItem) {
            // Bu seçici yalnız aşağıda etiketlenmiş NSMenuItem'lara atanır.
            let index = unsafe { sender.tag() } as usize;
            self.ivars().borrow_mut().push_back(index);
        }
    }
);

pub(super) struct Menu {
    bar: Retained<NSMenu>,
    target: Retained<Target>,
    headings: Vec<(Retained<NSMenuItem>, &'static str, &'static str)>,
    items: Vec<(Command, Retained<NSMenuItem>)>,
    quit: Option<Retained<NSMenuItem>>,
    last: Option<State>,
}

impl Menu {
    pub fn new() -> Self {
        let mtm = MainThreadMarker::new().expect("AppKit ana iş parçacığı");
        let app = NSApplication::sharedApplication(mtm);
        let target = mtm.alloc().set_ivars(RefCell::new(VecDeque::new()));
        // SAFETY: winit, resumed çağrısından önce uygulama menüsünü kurar.
        // NSObject.init, aynı ana iş parçacığına bağlı Target nesnesini döndürür.
        let mut menu = unsafe {
            let bar = app.mainMenu().expect("winit ana menüsü");
            let quit = bar
                .itemAtIndex(0)
                .and_then(|root| root.submenu())
                .and_then(|m| {
                    (0..m.numberOfItems())
                        .filter_map(|i| m.itemAtIndex(i))
                        .find(|item| item.action() == Some(sel!(terminate:)))
                });
            if let Some(item) = &quit {
                // ⌘Q da ⌘W gibi winit CloseRequested üzerinden kaydı korur.
                item.setAction(Some(sel!(performClose:)));
            }
            Self {
                bar,
                target: msg_send_id![super(target), init],
                headings: vec![],
                items: vec![],
                quit,
                last: None,
            }
        };
        let project = menu.section("Proje", "Project");
        menu.add(&project, Command::Projects);
        menu.add(&project, Command::NewProject);
        menu.add(&project, Command::Open);
        let scene = menu.section("Sahne", "Scene");
        menu.add(&scene, Command::Save);
        scene.addItem(&NSMenuItem::separatorItem(mtm));
        menu.add(&scene, Command::Play);
        menu.add(&scene, Command::Pause);
        menu.add(&scene, Command::Restart);

        let edit = menu.section("Düzen", "Edit");
        menu.add(&edit, Command::Undo);
        menu.add(&edit, Command::Redo);
        edit.addItem(&NSMenuItem::separatorItem(mtm));
        menu.add(&edit, Command::AddBox);
        menu.add(&edit, Command::AddSphere);
        menu.add(&edit, Command::AddPointLight);
        menu.add(&edit, Command::AddSpotLight);
        menu.add(&edit, Command::Duplicate);
        menu.add(&edit, Command::Delete);
        edit.addItem(&NSMenuItem::separatorItem(mtm));
        menu.add(&edit, Command::Ground);
        menu.add(&edit, Command::Revert);

        let view = menu.section("Görünüm", "View");
        menu.add(&view, Command::Reset);
        menu.add(&view, Command::Hide);
        view.addItem(&NSMenuItem::separatorItem(mtm));
        for key in OptionKey::ALL {
            menu.add(&view, Command::Toggle(key));
        }
        view.addItem(&NSMenuItem::separatorItem(mtm));
        for lang in [Lang::Tr, Lang::En] {
            menu.add(&view, Command::Language(lang));
        }

        let window = menu.section("Pencere", "Window");
        // SAFETY: Bu üç standart eylem AppKit yanıtlayıcı zincirine gider.
        unsafe {
            for (tr, en, key, action) in [
                ("Kapat", "Close", "w", sel!(performClose:)),
                (
                    "Simge Durumuna Küçült",
                    "Minimize",
                    "m",
                    sel!(performMiniaturize:),
                ),
                ("Büyüt", "Zoom", "", sel!(performZoom:)),
            ] {
                let item = window.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(tr),
                    Some(action),
                    &NSString::from_str(key),
                );
                menu.headings.push((item, tr, en));
            }
        }
        window.addItem(&NSMenuItem::separatorItem(mtm));
        for tab in Tab::ALL {
            menu.add(&window, Command::Tab(tab));
        }
        window.addItem(&NSMenuItem::separatorItem(mtm));
        menu.add(&window, Command::ResetLayout);
        menu.add(&window, Command::Settings);
        menu.add(&window, Command::Share);

        let help = menu.section("Yardım", "Help");
        menu.add(&help, Command::Help);
        // SAFETY: Bu iki menü ana menüye bağlıdır. AppKit pencere
        // listesini ve standart yardım aramasını kendisi yönetir.
        unsafe {
            app.setWindowsMenu(Some(&window));
            app.setHelpMenu(Some(&help));
        }
        menu
    }

    fn section(&mut self, tr: &'static str, en: &'static str) -> Retained<NSMenu> {
        let mtm = MainThreadMarker::from(&*self.bar);
        let title = NSString::from_str(tr);
        // SAFETY: Her yeni alt menü tek bir üst öğeye eklenir. Etkinlik
        // denetimini egui'nin güncel durumuyla sync yapar.
        unsafe {
            let section = NSMenu::initWithTitle(mtm.alloc(), &title);
            section.setAutoenablesItems(false);
            let item =
                self.bar
                    .addItemWithTitle_action_keyEquivalent(&title, None, &NSString::new());
            item.setSubmenu(Some(&section));
            self.headings.push((item, tr, en));
            section
        }
    }

    fn add(&mut self, section: &NSMenu, command: Command) {
        // SAFETY: Target ana iş parçacığında yaşar, tüm menü öğelerinden
        // uzun ömürlüdür. Etiketler menü ömrü boyunca değişmez.
        unsafe {
            let item = section.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str(command.label(State::default())),
                Some(sel!(lumaEditorCommand:)),
                &NSString::from_str(command.key(false)),
            );
            if matches!(command, Command::Redo | Command::Projects) {
                item.setKeyEquivalentModifierMask(
                    Mods::NSEventModifierFlagCommand | Mods::NSEventModifierFlagShift,
                );
            }
            item.setTag(self.items.len() as isize);
            item.setTarget(Some(&self.target));
            self.items.push((command, item));
        }
    }

    pub fn sync(&mut self, state: State) {
        let last = self.last.replace(state);
        if last == Some(state) {
            return;
        }
        // SAFETY: Öğeler ve başlıklar ana menüye aittir. setState: imzası
        // NSControlStateValue (NSInteger), Rust'ta isize. Bu tek ileti için
        // tüm NSCell bağlarını etkinleştirmeye gerek yok.
        unsafe {
            if last.is_none_or(|prev| prev.lang != state.lang) {
                for (item, tr, en) in &self.headings {
                    let title = NSString::from_str(state.lang.t(tr, en));
                    item.setTitle(&title);
                    if let Some(menu) = item.submenu() {
                        menu.setTitle(&title);
                    }
                }
            }
            for &(cmd, ref item) in &self.items {
                if last.is_none_or(|prev| cmd.label(prev) != cmd.label(state)) {
                    item.setTitle(&NSString::from_str(cmd.label(state)));
                }
                if last.is_none_or(|prev| cmd.enabled(prev) != cmd.enabled(state)) {
                    item.setEnabled(cmd.enabled(state));
                }
                if last.is_none_or(|prev| cmd.checked(prev) != cmd.checked(state)) {
                    let checked = isize::from(cmd.checked(state));
                    let _: () = msg_send![&**item, setState: checked];
                }
                if last.is_none_or(|prev| cmd.key(prev.typing) != cmd.key(state.typing)) {
                    item.setKeyEquivalent(&NSString::from_str(cmd.key(state.typing)));
                }
            }
        }
    }

    pub fn next(&mut self) -> Option<Command> {
        let index = self.target.ivars().borrow_mut().pop_front()?;
        self.items.get(index).map(|(cmd, _)| *cmd)
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        let app = NSApplication::sharedApplication(MainThreadMarker::from(&*self.bar));
        // SAFETY: Yalnız kendi eklediğimiz öğeleri kaldır. winit uygulama
        // menüsünü ve servislerini koru. Zayıf hedef serbest kalmadan ayır.
        unsafe {
            app.setHelpMenu(None);
            app.setWindowsMenu(None);
            if let Some(item) = &self.quit {
                item.setAction(Some(sel!(terminate:)));
            }
            for (_, item) in &self.items {
                item.setTarget(None);
            }
            for (item, _, _) in &self.headings {
                if self.bar.indexOfItem(item) >= 0 {
                    self.bar.removeItem(item);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_edits_keep_their_own_undo_and_redo() {
        let mut s = State {
            can_undo: true,
            can_redo: true,
            can_add: true,
            editable: true,
            editing: true,
            ..State::default()
        };
        // AppKit ⇧⌘Z için büyük harfle eşleştirir.
        assert_eq!(Command::Undo.key(s.typing), "z");
        assert_eq!(Command::Redo.key(s.typing), "Z");
        assert_eq!(Command::Duplicate.key(s.typing), "d");
        assert_eq!(Command::Delete.key(s.typing), "\u{8}");
        for typing in [true, false] {
            s.typing = typing;
            for command in [
                Command::Undo,
                Command::Redo,
                Command::Duplicate,
                Command::Delete,
            ] {
                assert_eq!(command.enabled(s), !typing);
                assert_eq!(command.key(typing).is_empty(), typing);
            }
        }
    }

    #[test]
    fn native_commands_reflect_the_visible_workspace() {
        let mut s = State {
            lang: Lang::Tr,
            editing: true,
            visible: true,
            ..State::default()
        };
        assert_eq!(Command::Play.label(s), "Oynat");
        assert!(!Command::Pause.enabled(s));
        assert!(!Command::Save.enabled(s));
        assert!(!Command::Ground.enabled(s));
        assert!(Command::Language(Lang::Tr).checked(s));
        for (i, tab) in Tab::ALL.into_iter().enumerate() {
            s.tabs[i] = true;
            assert!(Command::Tab(tab).checked(s));
        }
        for (i, key) in OptionKey::ALL.into_iter().enumerate() {
            s.flags[i] = true;
            assert!(Command::Toggle(key).checked(s));
        }
        assert!(!Command::Toggle(OptionKey::FrameGen).enabled(s));
        s.frame_gen_supported = true;
        assert!(Command::Toggle(OptionKey::FrameGen).enabled(s));
        s.lang = Lang::En;
        s.visible = false;
        s.editing = false;
        assert_eq!(Command::Play.label(s), "Stop");
        assert!(Command::Pause.enabled(s));
        assert_eq!(Command::Hide.label(s), "Show Panels");
        assert!(!Command::Tab(Tab::Details).checked(s));
        assert!(!Command::Language(Lang::Tr).checked(s));
    }
}
