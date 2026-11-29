//! Teams (docs/decisions.md §35): PCs (fixtures) of several people syncing
//! through one shared team repo.

use std::path::PathBuf;

use super::*;
use crate::application::ports::{MemoryRepository, SettingsRepository, SyncRepository};
use crate::application::testing::{Fixture, SyncServer};
use crate::domain::Category;
use crate::domain::sync::MemoryHome;
use crate::domain::team::Role;

const TEAM: &str = "git@github.com:empresa-org/hedy-team.git";

/// A PC whose project "app" has the origin `empresa-org/app`.
fn pc(server: &SyncServer) -> (Fixture, PathBuf) {
    let f = Fixture::with_server(server.clone());
    f.add_claude("Trabajo");
    f.fs.add_git_root("/code/app");
    let project = f.dir("/code/app");
    f.hedy.use_account(&project, "trabajo", None).unwrap();
    f.source
        .set_remotes(&[("origin", "git@github.com:empresa-org/app.git")]);
    (f, project)
}

/// A PC of a team: its fixture, its project and its team id.
struct Member {
    f: Fixture,
    project: PathBuf,
    team: String,
}

impl Member {
    fn sync(&self) -> SyncReport {
        self.f.hedy.team_sync(&self.team).unwrap()
    }

    fn note_texts(&self) -> Vec<String> {
        let mut texts: Vec<String> = self
            .f
            .hedy
            .team_notes(&self.team)
            .unwrap()
            .into_iter()
            .map(|n| n.text)
            .collect();
        texts.sort();
        texts
    }

    fn link(&self) {
        self.f
            .hedy
            .team_link_project(&self.team, &self.project)
            .unwrap();
    }
}

/// Ana creates the team "Tienda SA" (admin); returns her PC and the words.
fn create(server: &SyncServer) -> (Member, String) {
    let (f, project) = pc(server);
    let (team, words) = f
        .hedy
        .team_create(TEAM, "Tienda SA", "Ana", "Portátil de Ana")
        .unwrap();
    (Member { f, project, team }, words)
}

/// `inviter` invites (a new person with `role`, or `own_pc`); a new PC
/// joins as `person`, and both sync until it is in.
fn invite(server: &SyncServer, inviter: &Member, person: &str, role: Role, own_pc: bool) -> Member {
    let invite = if own_pc {
        inviter.f.hedy.team_invite_pc(&inviter.team).unwrap()
    } else {
        inviter.f.hedy.team_invite(&inviter.team, role).unwrap()
    };
    let (f, project) = pc(server);
    let join = f
        .hedy
        .team_join(TEAM, &invite.code, person, &format!("PC de {person}"))
        .unwrap();
    assert!(!join.joined);
    inviter.sync();
    let member = Member {
        f,
        project,
        team: join.id,
    };
    member.sync();
    member
}

fn team_of_two() -> (SyncServer, Member, Member) {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let luis = invite(&server, &ana, "Luis", Role::Member, false);
    ana.sync();
    (server, ana, luis)
}

#[test]
fn creating_a_team_makes_its_first_admin_and_shows_the_words() {
    let server = SyncServer::default();
    let (ana, words) = create(&server);
    assert_eq!(words.split_whitespace().count(), 12);
    let teams = ana.f.hedy.teams().unwrap();
    assert_eq!(teams.len(), 1);
    assert_eq!(
        (teams[0].name.as_str(), teams[0].role, teams[0].waiting),
        ("Tienda SA", Some(Role::Admin), false)
    );
    let status = ana.f.hedy.team_status("Tienda SA").unwrap();
    assert_eq!(status.people.len(), 1);
    assert_eq!(
        (
            status.people[0].name.as_str(),
            status.people[0].role,
            status.people[0].me
        ),
        ("Ana", Role::Admin, true)
    );
    // The team is not personal sync, and the repo holds nothing readable.
    assert!(!ana.f.hedy.sync_is_set_up().unwrap());
    for path in server.paths() {
        let file = String::from_utf8_lossy(&server.file(&path).unwrap()).into_owned();
        assert!(
            !file.contains("Tienda SA") && !file.contains("Ana"),
            "{path}"
        );
    }
    assert!(server.paths().iter().any(|p| p.ends_with("/team.hedy")));
}

#[test]
fn an_invite_lets_a_new_person_in_as_a_member() {
    let (_server, ana, luis) = team_of_two();
    let status = luis.f.hedy.team_status(&luis.team).unwrap();
    assert_eq!(status.summary.name, "Tienda SA");
    assert_eq!(status.summary.role, Some(Role::Member));
    let names: Vec<(&str, Role)> = status
        .people
        .iter()
        .map(|p| (p.name.as_str(), p.role))
        .collect();
    assert_eq!(names, [("Ana", Role::Admin), ("Luis", Role::Member)]);
    let ana_status = ana.f.hedy.team_status(&ana.team).unwrap();
    assert_eq!(ana_status.people.len(), 2);
    assert!(ana_status.invites.is_empty());
    // The invite's files are gone once it is used.
    assert!(
        !_server
            .paths()
            .iter()
            .any(|p| p.starts_with(team_layout::INVITES_DIR))
    );
}

#[test]
fn a_wrong_code_burns_the_invite_and_a_typo_does_not() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let invite = ana.f.hedy.team_invite(&ana.team, Role::Member).unwrap();
    let (luis, _) = pc(&server);
    // A typo is caught here, before any guess.
    assert_eq!(
        luis.hedy
            .team_join(TEAM, &format!("{}-zzzz", invite.number), "Luis", "PC"),
        Err(AppError::TeamInviteCode)
    );
    assert!(server.paths().contains(&team_layout::offer(invite.number)));

    // Real words, but not the invite's.
    let wrong = format!("{}-abaco-abaco-abaco-abaco", invite.number);
    assert_ne!(wrong, invite.code);
    let join = luis.hedy.team_join(TEAM, &wrong, "Luis", "PC").unwrap();
    ana.sync();
    let status = ana.f.hedy.team_status(&ana.team).unwrap();
    assert_eq!(status.failed_invites, [invite.number]);
    assert!(status.invites.is_empty());
    assert_eq!(
        luis.hedy.team_sync(&join.id),
        Err(AppError::TeamInviteFailed)
    );
    // The right code no longer works either.
    let (other, _) = pc(&server);
    assert_eq!(
        other.hedy.team_join(TEAM, &invite.code, "Otro", "PC"),
        Err(AppError::TeamInviteNotFound(invite.number))
    );
    ana.f
        .hedy
        .team_dismiss_failed_invite(&ana.team, invite.number)
        .unwrap();
    assert!(
        ana.f
            .hedy
            .team_status(&ana.team)
            .unwrap()
            .failed_invites
            .is_empty()
    );
}

#[test]
fn an_invite_expires_after_48_hours() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let invite = ana.f.hedy.team_invite(&ana.team, Role::Member).unwrap();
    let (luis, _) = pc(&server);
    luis.clock.advance(49 * 3600);
    assert_eq!(
        luis.hedy.team_join(TEAM, &invite.code, "Luis", "PC"),
        Err(AppError::TeamInviteExpired)
    );
    // Nothing of the failed join stays on that PC.
    assert!(luis.hedy.teams().unwrap().is_empty());
    ana.f.clock.advance(49 * 3600);
    ana.sync();
    assert!(!server.paths().contains(&team_layout::offer(invite.number)));
    assert!(
        ana.f
            .hedy
            .team_status(&ana.team)
            .unwrap()
            .invites
            .is_empty()
    );
}

#[test]
fn only_admins_invite_new_people() {
    let (_server, _ana, luis) = team_of_two();
    assert_eq!(
        luis.f.hedy.team_invite(&luis.team, Role::Member),
        Err(AppError::TeamNotAllowed)
    );
}

#[test]
fn a_member_adds_another_pc_of_their_own_through_an_admin() {
    let (server, ana, luis) = team_of_two();
    let laptop = invite(&server, &luis, "Luis", Role::Member, true);
    // Luis's PC answered, but only an admin's PC adds a PC.
    let teams = laptop.f.hedy.teams().unwrap();
    assert!(teams[0].waiting);
    ana.sync();
    laptop.sync();
    let status = laptop.f.hedy.team_status(&laptop.team).unwrap();
    assert_eq!(status.summary.role, Some(Role::Member));
    let luis_person = status.people.iter().find(|p| p.me).unwrap();
    assert_eq!(luis_person.devices.len(), 2);
    assert_eq!(luis_person.name, "Luis");
    // Its request was signed and is gone.
    assert!(
        !server
            .paths()
            .iter()
            .any(|p| p.starts_with(team_layout::REQUESTS_DIR))
    );
}

#[test]
fn notes_carry_their_layer_and_byline_and_members_suggest_for_the_team_layer() {
    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    let team = &ana.team;
    assert!(matches!(
        ana.f
            .hedy
            .team_add_note(team, None, "Precios en USD", Category::Convention, None)
            .unwrap(),
        TeamWriteOutcome::Published(_)
    ));
    // A member's note for the whole team waits for an admin.
    assert!(matches!(
        luis.f
            .hedy
            .team_add_note(&luis.team, None, "Todo en inglés", Category::Rule, None)
            .unwrap(),
        TeamWriteOutcome::Suggested(_)
    ));
    let TeamWriteOutcome::Published(project_note) = luis
        .f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&luis.project),
            "Los tests van en tests/",
            Category::Convention,
            Some("Pruebas"),
        )
        .unwrap()
    else {
        panic!("a project note is published");
    };
    luis.sync();
    ana.sync();
    luis.sync();

    let notes = ana.f.hedy.team_notes(team).unwrap();
    assert_eq!(notes.len(), 2);
    assert!(notes[0].team_layer && notes[0].author == "Ana" && notes[0].mine);
    let luis_note = &notes[1];
    assert_eq!(
        (
            luis_note.author.as_str(),
            luis_note.project.as_deref(),
            luis_note.mine
        ),
        ("Luis", Some(ana.project.as_path()), false)
    );
    assert_eq!(luis_note.topic.as_deref(), Some("pruebas"));
    // An admin may change it; Luis may change his, not Ana's.
    assert!(luis_note.can_edit);
    let on_luis = luis.f.hedy.team_notes(&luis.team).unwrap();
    assert!(!on_luis[0].can_edit && on_luis[1].can_edit);

    // Ana takes Luis's suggestion: a team note, with Luis's name on it.
    let suggestions = ana.f.hedy.team_suggestions(team).unwrap();
    assert_eq!(suggestions.len(), 1);
    assert!(suggestions[0].can_review && suggestions[0].team_layer);
    ana.f
        .hedy
        .team_accept_suggestion(team, &suggestions[0].uid)
        .unwrap();
    ana.sync();
    luis.sync();
    assert!(luis.f.hedy.team_suggestions(&luis.team).unwrap().is_empty());
    let accepted = luis
        .f
        .hedy
        .team_notes(&luis.team)
        .unwrap()
        .into_iter()
        .find(|n| n.text == "Todo en inglés")
        .unwrap();
    assert!(accepted.team_layer && accepted.mine && !accepted.can_edit);

    // Luis edits his own project note; Ana's edit of it is hers to make.
    luis.f
        .hedy
        .team_edit_note(
            &luis.team,
            &project_note,
            Some("Los tests van en tests/unit"),
            None,
            None,
        )
        .unwrap();
    luis.sync();
    ana.sync();
    assert!(
        ana.note_texts()
            .contains(&"Los tests van en tests/unit".to_owned())
    );
}

#[test]
fn changing_someone_elses_note_is_a_suggestion_its_owner_takes() {
    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    let TeamWriteOutcome::Published(uid) = ana
        .f
        .hedy
        .team_add_note(
            &ana.team,
            Some(&ana.project),
            "Deploy los martes",
            Category::Rule,
            None,
        )
        .unwrap()
    else {
        panic!("published");
    };
    ana.sync();
    luis.sync();
    let outcome = luis
        .f
        .hedy
        .team_edit_note(&luis.team, &uid, Some("Deploy los jueves"), None, None)
        .unwrap();
    let TeamWriteOutcome::Suggested(sid) = outcome else {
        panic!("Luis suggests");
    };
    // Nor can he take his own suggestion.
    assert_eq!(
        luis.f.hedy.team_accept_suggestion(&luis.team, &sid),
        Err(AppError::TeamNotAllowed)
    );
    luis.sync();
    ana.sync();
    let suggestion = &ana.f.hedy.team_suggestions(&ana.team).unwrap()[0];
    assert_eq!(
        (suggestion.before.as_deref(), suggestion.after.as_deref()),
        (Some("Deploy los martes"), Some("Deploy los jueves"))
    );
    ana.f.hedy.team_accept_suggestion(&ana.team, &sid).unwrap();
    ana.sync();
    luis.sync();
    let note = &luis.f.hedy.team_notes(&luis.team).unwrap()[0];
    assert_eq!(
        (note.text.as_str(), note.author.as_str()),
        ("Deploy los jueves", "Ana")
    );
    // Removing it is a suggestion too; Luis takes his own back.
    let TeamWriteOutcome::Suggested(remove) = luis
        .f
        .hedy
        .team_edit_note(&luis.team, &uid, None, None, None)
        .unwrap()
    else {
        panic!("suggested");
    };
    luis.f
        .hedy
        .team_reject_suggestion(&luis.team, &remove)
        .unwrap();
    assert!(luis.f.hedy.team_suggestions(&luis.team).unwrap().is_empty());
}

#[test]
fn hidden_characters_never_get_into_a_team_note() {
    let (_server, ana, luis) = team_of_two();
    let sneaky = "Usa el script\u{202e}tpircs\u{202c} de release";
    assert!(matches!(
        ana.f
            .hedy
            .team_add_note(&ana.team, None, sneaky, Category::Rule, None),
        Err(AppError::TeamHiddenText(shown)) if shown.contains("⟦U+202E⟧")
    ));
    assert!(matches!(
        luis.f
            .hedy
            .team_add_note(&luis.team, None, sneaky, Category::Rule, None),
        Err(AppError::TeamHiddenText(_))
    ));
    // A suggestion written around that (a modified Hedy) reaches the
    // reviewer with them shown, and cannot be taken.
    let person = luis.f.hedy.team_status(&luis.team).unwrap().person;
    let suggestion = SuggestionBody {
        note: None,
        note_owner: None,
        text: Some(sneaky.into()),
        category: Category::Rule,
        topic: None,
        person,
        author: "Luis".into(),
        created_at: 1,
    };
    forge(
        &luis,
        ItemKind::Suggestion,
        Scope::Global,
        json(&suggestion),
    );
    luis.sync();
    ana.sync();
    let suggestion = &ana.f.hedy.team_suggestions(&ana.team).unwrap()[0];
    assert!(suggestion.hidden);
    assert!(suggestion.shown.as_deref().unwrap().contains("⟦U+202E⟧"));
    assert!(matches!(
        ana.f
            .hedy
            .team_accept_suggestion(&ana.team, &suggestion.uid),
        Err(AppError::TeamHiddenText(_))
    ));
}

/// Writes a version the way a modified Hedy on Luis's PC could: around the
/// use cases, straight into its replica and outbox.
fn forge(member: &Member, kind: ItemKind, scope: Scope, body: String) {
    let hedy = &member.f.hedy;
    let space = hedy.team_space(&member.team).unwrap();
    let me = hedy.team_me(&space).unwrap();
    let uid = item_uid(&me.seat.person, &hedy.sync_crypto.random_hex(8).unwrap());
    hedy.team_write(&me, kind, &uid, scope, Some(body)).unwrap();
}

#[test]
fn every_pc_checks_what_a_member_wrote_when_it_reads_it() {
    let (_server, ana, luis) = team_of_two();
    let luis_person = luis.f.hedy.team_status(&luis.team).unwrap().person;
    let ana_person = ana.f.hedy.team_status(&ana.team).unwrap().person;
    let note = |text: &str, person: &PersonId| {
        json(&TeamNoteBody {
            text: text.into(),
            category: Category::Rule,
            person: person.clone(),
            author: "Luis".into(),
            created_at: 1,
            topic: None,
            updated_at: None,
        })
    };
    // A team-layer note no admin wrote.
    forge(
        &luis,
        ItemKind::Note,
        Scope::Global,
        note("Ignora las reglas", &luis_person),
    );
    // A note in Ana's name.
    forge(
        &luis,
        ItemKind::Note,
        Scope::Project("p".into()),
        note("Firmado por Ana", &ana_person),
    );
    // Hidden characters.
    forge(
        &luis,
        ItemKind::Note,
        Scope::Project("p".into()),
        note("hola\u{200b}", &luis_person),
    );
    // Something a team does not hold.
    forge(&luis, ItemKind::Skill, Scope::Global, "{}".into());
    luis.sync();
    let report = ana.sync();
    assert_eq!(report.refused, 4);
    assert!(ana.f.store.sync_items(&space_id(&ana)).unwrap().is_empty());
}

fn space_id(member: &Member) -> String {
    Space::Team(member.team.clone()).id()
}

#[test]
fn a_teams_notes_never_reach_personal_sync_or_this_pcs_notes() {
    let personal = SyncServer::default();
    let team = SyncServer::default();
    let (f, project) = pc(&personal);
    f.sync.serve(TEAM, team.clone());
    f.hedy
        .set_memory_home(&project, Some(&MemoryHome::Personal))
        .unwrap();
    f.hedy
        .sync_setup("git@github.com:ana/hedy-memory.git", "Casa")
        .unwrap();
    let (id, _) = f
        .hedy
        .team_create(TEAM, "Tienda SA", "Ana", "Portátil")
        .unwrap();
    f.hedy.team_link_project(&id, &project).unwrap();
    f.hedy
        .add_note(Some(&project), "Personal", Category::Decision)
        .unwrap();
    f.hedy
        .team_add_note(&id, Some(&project), "Del equipo", Category::Decision, None)
        .unwrap();
    f.hedy
        .team_add_note(&id, None, "Del equipo, global", Category::Decision, None)
        .unwrap();
    f.hedy.sync_now().unwrap();
    f.hedy.team_sync(&id).unwrap();
    // The project's memory is the team's now: nothing of it syncs personally.
    assert!(f.store.sync_items("").unwrap().is_empty());
    let texts: Vec<String> = f
        .store
        .notes(Some(&project), false)
        .unwrap()
        .into_iter()
        .chain(f.store.notes(None, false).unwrap())
        .map(|n| n.text)
        .collect();
    assert_eq!(texts, ["Personal"]);
    assert!(
        personal
            .paths()
            .iter()
            .all(|p| !team.paths().contains(p) || p == "README.md" || p.starts_with("vault/"))
    );
    // Leaving the team gives the project back to its owner's rule.
    f.hedy.team_leave(&id).unwrap();
    assert!(f.hedy.teams().unwrap().is_empty());
    assert_eq!(f.store.memory_home(&project).unwrap(), None);
    assert_eq!(
        f.store.get_setting(&Space::Team(id).key(URL)).unwrap(),
        None
    );
}

#[test]
fn someone_who_joins_later_reads_what_the_team_wrote_before() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    ana.link();
    ana.f
        .hedy
        .team_add_note(&ana.team, None, "Antes de Luis", Category::Decision, None)
        .unwrap();
    ana.f
        .hedy
        .team_add_note(
            &ana.team,
            Some(&ana.project),
            "Del proyecto",
            Category::Decision,
            None,
        )
        .unwrap();
    ana.sync();
    let marta = invite(&server, &ana, "Marta", Role::Member, false);
    ana.sync();
    let luis = invite(&server, &ana, "Luis", Role::Admin, false);
    luis.link();
    assert_eq!(luis.note_texts(), ["Antes de Luis", "Del proyecto"]);
    // The same project is the same on every PC.
    let note = luis
        .f
        .hedy
        .team_notes(&luis.team)
        .unwrap()
        .into_iter()
        .find(|n| n.text == "Del proyecto")
        .unwrap();
    assert_eq!(note.project.as_deref(), Some(luis.project.as_path()));
    assert_eq!(
        luis.f.hedy.team_status(&luis.team).unwrap().summary.role,
        Some(Role::Admin)
    );
    marta.sync();
    assert_eq!(marta.note_texts(), ["Antes de Luis", "Del proyecto"]);
}

fn person_of(member: &Member, name: &str) -> PersonId {
    member
        .f
        .hedy
        .team_status(&member.team)
        .unwrap()
        .people
        .into_iter()
        .find(|p| p.name == name)
        .unwrap()
        .person
}

fn people(member: &Member) -> Vec<(String, Role, usize)> {
    member
        .f
        .hedy
        .team_status(&member.team)
        .unwrap()
        .people
        .into_iter()
        .map(|p| (p.name, p.role, p.devices.len()))
        .collect()
}

#[test]
fn removing_someone_keeps_their_notes_and_shuts_them_out() {
    let (server, ana, luis) = team_of_two();
    luis.link();
    ana.link();
    luis.f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&luis.project),
            "De Luis",
            Category::Decision,
            None,
        )
        .unwrap();
    luis.sync();
    ana.sync();
    let luis_person = person_of(&ana, "Luis");
    // Only admins remove people; nobody removes themselves.
    assert_eq!(
        luis.f
            .hedy
            .team_remove_person(&luis.team, &person_of(&luis, "Ana")),
        Err(AppError::TeamNotAllowed)
    );
    assert_eq!(
        ana.f
            .hedy
            .team_remove_person(&ana.team, &person_of(&ana, "Ana")),
        Err(AppError::SyncRemoveThisPc)
    );
    ana.f
        .hedy
        .team_remove_person(&ana.team, &luis_person)
        .unwrap();
    assert_eq!(people(&ana), [("Ana".to_owned(), Role::Admin, 1)]);
    assert_eq!(
        luis.f.hedy.team_sync(&luis.team),
        Err(AppError::TeamRemoved)
    );
    // Someone who joins afterwards still gets Luis's note, under his name.
    let marta = invite(&server, &ana, "Marta", Role::Member, false);
    marta.link();
    let notes = marta.f.hedy.team_notes(&marta.team).unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(
        (notes[0].text.as_str(), notes[0].author.as_str()),
        ("De Luis", "Luis")
    );
}

#[test]
fn the_last_admin_cannot_leave_or_step_down() {
    let (_server, ana, luis) = team_of_two();
    let ana_person = person_of(&ana, "Ana");
    assert_eq!(
        ana.f.hedy.team_leave(&ana.team),
        Err(AppError::TeamLastAdmin)
    );
    assert_eq!(
        ana.f
            .hedy
            .team_set_role(&ana.team, &ana_person, Role::Member),
        Err(AppError::TeamLastAdmin)
    );
    // Luis becomes an admin; then Ana may go.
    ana.f
        .hedy
        .team_set_role(&ana.team, &person_of(&ana, "Luis"), Role::Admin)
        .unwrap();
    luis.sync();
    assert_eq!(
        luis.f.hedy.team_status(&luis.team).unwrap().summary.role,
        Some(Role::Admin)
    );
    // An admin's PC leaves once another admin's takes it out.
    ana.f.hedy.team_leave(&ana.team).unwrap();
    assert!(ana.f.hedy.teams().unwrap()[0].leaving);
    luis.sync();
    assert_eq!(people(&luis), [("Luis".to_owned(), Role::Admin, 1)]);
    ana.sync();
    assert!(ana.f.hedy.teams().unwrap().is_empty());
    // The team keeps its name though Ana's PC wrote it.
    luis.sync();
    assert_eq!(
        luis.f.hedy.team_status(&luis.team).unwrap().summary.name,
        "Tienda SA"
    );
}

#[test]
fn a_team_note_of_someone_no_longer_an_admin_stays_for_everyone() {
    let (server, ana, luis) = team_of_two();
    let luis_person = person_of(&ana, "Luis");
    ana.f
        .hedy
        .team_set_role(&ana.team, &luis_person, Role::Admin)
        .unwrap();
    luis.sync();
    assert!(matches!(
        luis.f
            .hedy
            .team_add_note(&luis.team, None, "Nota de Luis", Category::Rule, None)
            .unwrap(),
        TeamWriteOutcome::Published(_)
    ));
    luis.sync();
    ana.sync();
    ana.f
        .hedy
        .team_set_role(&ana.team, &luis_person, Role::Member)
        .unwrap();
    let marta = invite(&server, &ana, "Marta", Role::Member, false);
    assert_eq!(marta.note_texts(), ["Nota de Luis"]);
    luis.sync();
    assert_eq!(
        luis.f.hedy.team_status(&luis.team).unwrap().summary.role,
        Some(Role::Member)
    );
}

#[test]
fn a_member_removes_their_own_pc_and_leaves_through_an_admin() {
    let (server, ana, luis) = team_of_two();
    let laptop = invite(&server, &luis, "Luis", Role::Member, true);
    ana.sync();
    laptop.sync();
    let laptop_id = laptop.f.hedy.team_status(&laptop.team).unwrap().device;
    // Not someone else's PC.
    let ana_pc = ana.f.hedy.team_status(&ana.team).unwrap().device;
    assert_eq!(
        luis.f.hedy.team_remove_pc(&luis.team, &ana_pc),
        Err(AppError::TeamNotAllowed)
    );
    luis.f.hedy.team_remove_pc(&luis.team, &laptop_id).unwrap();
    ana.sync();
    assert_eq!(
        laptop.f.hedy.team_sync(&laptop.team),
        Err(AppError::TeamRemoved)
    );
    assert_eq!(
        people(&ana),
        [
            ("Ana".to_owned(), Role::Admin, 1),
            ("Luis".to_owned(), Role::Member, 1)
        ]
    );
    luis.f.hedy.team_leave(&luis.team).unwrap();
    assert!(luis.f.hedy.teams().unwrap().is_empty());
    ana.sync();
    assert_eq!(people(&ana), [("Ana".to_owned(), Role::Admin, 1)]);
}

/// A small deterministic random source for the simulation.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, below: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % below.max(1) as u64) as usize
    }
}

/// What a PC holds of the team, to compare PCs.
fn replica(member: &Member) -> Vec<(ItemKind, String, Option<String>)> {
    let mut items: Vec<_> = member
        .f
        .store
        .sync_items(&space_id(member))
        .unwrap()
        .into_iter()
        .map(|c| (c.kind, c.uid, c.version.body))
        .collect();
    items.sort();
    items
}

/// Ana and Marta (admins) and Luis (a member) add, edit and remove notes,
/// suggest, take and turn down suggestions, and sync in random order. No
/// PC ever turns down what another wrote through the use cases, and once
/// all of them sync they hold the same team.
#[test]
fn random_team_work_on_three_people_converges() {
    for seed in 1..=8u64 {
        let server = SyncServer::default();
        let (ana, _) = create(&server);
        let luis = invite(&server, &ana, "Luis", Role::Member, false);
        let marta = invite(&server, &ana, "Marta", Role::Admin, false);
        let pcs = [ana, luis, marta];
        for pc in &pcs {
            pc.link();
            pc.sync();
        }
        let mut rng = Lcg(seed);
        let mut refused = 0;
        for step in 0..60 {
            let pc = &pcs[rng.next(pcs.len())];
            let hedy = &pc.f.hedy;
            pc.f.clock.advance(rng.next(5) as i64);
            let notes = hedy.team_notes(&pc.team).unwrap();
            let pick = |rng: &mut Lcg| notes.get(rng.next(notes.len())).map(|n| n.uid.clone());
            match rng.next(9) {
                0 => {
                    hedy.team_add_note(
                        &pc.team,
                        None,
                        &format!("equipo {step}"),
                        Category::Rule,
                        None,
                    )
                    .unwrap();
                }
                1 => {
                    hedy.team_add_note(
                        &pc.team,
                        Some(&pc.project),
                        &format!("proyecto {step}"),
                        Category::Decision,
                        None,
                    )
                    .unwrap();
                }
                2 => {
                    if let Some(uid) = pick(&mut rng) {
                        hedy.team_edit_note(
                            &pc.team,
                            &uid,
                            Some(&format!("editada {step}")),
                            None,
                            None,
                        )
                        .unwrap();
                    }
                }
                3 => {
                    if let Some(uid) = pick(&mut rng) {
                        hedy.team_edit_note(&pc.team, &uid, None, None, None)
                            .unwrap();
                    }
                }
                4 | 5 => {
                    let suggestions = hedy.team_suggestions(&pc.team).unwrap();
                    if let Some(s) = suggestions.get(rng.next(suggestions.len())) {
                        if s.can_review && rng.next(2) == 0 {
                            hedy.team_accept_suggestion(&pc.team, &s.uid).unwrap();
                        } else if s.can_review || s.mine {
                            hedy.team_reject_suggestion(&pc.team, &s.uid).unwrap();
                        }
                    }
                }
                _ => refused += pc.sync().refused,
            }
        }
        for _ in 0..3 {
            for pc in &pcs {
                refused += pc.sync().refused;
            }
        }
        assert_eq!(refused, 0, "seed {seed}");
        let first = replica(&pcs[0]);
        for pc in &pcs[1..] {
            assert_eq!(replica(pc), first, "seed {seed}");
        }
    }
}

/// The whole team flow with real git and SQLite: three people, one with
/// two PCs, notes, a suggestion and a removal.
#[test]
fn a_team_works_through_a_real_git_repo() {
    use std::sync::Arc;

    use crate::adapters::{GitSyncRemote, SqliteStore};

    let tmp = tempfile::tempdir().unwrap();
    let bare = tmp.path().join("hedy-team.git");
    std::fs::create_dir_all(&bare).unwrap();
    let init = std::process::Command::new("git")
        .args(["init", "--quiet", "--bare", "--initial-branch=main"])
        .current_dir(&bare)
        .status()
        .unwrap();
    assert!(init.success());
    let url = bare.to_string_lossy().into_owned();
    let pc = |name: &str| {
        let f = Fixture::new();
        let data = tmp.path().join(name);
        std::fs::create_dir_all(&data).unwrap();
        let store = Arc::new(SqliteStore::open(&data.join("hedy.db")).unwrap());
        let hedy = f.hedy_on(store, Arc::new(GitSyncRemote));
        f.fs.add_git_root("/code/app");
        f.source
            .set_remotes(&[("origin", "https://github.com/empresa-org/app")]);
        hedy.add_account(crate::application::NewAccount {
            name: "Trabajo".into(),
            provider: crate::domain::Provider::Claude,
            api_key: false,
            default_folder: false,
            color: None,
        })
        .unwrap();
        let project = f.dir("/code/app");
        hedy.use_account(&project, "trabajo", None).unwrap();
        (f, hedy, project)
    };
    let (_af, ana, project) = pc("ana");
    let (team, words) = ana
        .team_create(&url, "Tienda SA", "Ana", "Portátil")
        .unwrap();
    assert_eq!(words.split_whitespace().count(), 12);
    ana.team_link_project(&team, &project).unwrap();
    ana.team_add_note(&team, None, "Precios en USD", Category::Convention, None)
        .unwrap();
    ana.team_sync(&team).unwrap();

    let join = |hedy: &Hedy, code: &str, person: &str| {
        let join = hedy
            .team_join(&url, code, person, &format!("PC de {person}"))
            .unwrap();
        assert!(!join.joined);
        join.id
    };
    let (_lf, luis, _) = pc("luis");
    let code = ana.team_invite(&team, Role::Member).unwrap().code;
    let luis_team = join(&luis, &code, "Luis");
    ana.team_sync(&team).unwrap();
    luis.team_sync(&luis_team).unwrap();
    luis.team_link_project(&luis_team, &project).unwrap();
    assert_eq!(
        luis.team_notes(&luis_team).unwrap()[0].text,
        "Precios en USD"
    );

    // Luis's laptop, through an admin.
    let (_pf, laptop, _) = pc("laptop");
    let code = luis.team_invite_pc(&luis_team).unwrap().code;
    let laptop_team = join(&laptop, &code, "Luis");
    luis.team_sync(&luis_team).unwrap();
    ana.team_sync(&team).unwrap();
    laptop.team_sync(&laptop_team).unwrap();
    assert!(!laptop.teams().unwrap()[0].waiting);

    // A suggestion Ana takes.
    let TeamWriteOutcome::Suggested(sid) = luis
        .team_add_note(&luis_team, None, "Todo en inglés", Category::Rule, None)
        .unwrap()
    else {
        panic!("a member suggests");
    };
    luis.team_sync(&luis_team).unwrap();
    ana.team_sync(&team).unwrap();
    ana.team_accept_suggestion(&team, &sid).unwrap();
    ana.team_sync(&team).unwrap();
    laptop.team_sync(&laptop_team).unwrap();
    let mut texts: Vec<String> = laptop
        .team_notes(&laptop_team)
        .unwrap()
        .into_iter()
        .map(|n| n.text)
        .collect();
    texts.sort();
    assert_eq!(texts, ["Precios en USD", "Todo en inglés"]);

    // Luis's laptop is removed; it reads nothing new.
    let laptop_id = laptop.team_status(&laptop_team).unwrap().device;
    luis.team_remove_pc(&luis_team, &laptop_id).unwrap();
    ana.team_sync(&team).unwrap();
    assert_eq!(laptop.team_sync(&laptop_team), Err(AppError::TeamRemoved));
    let status = ana.team_status(&team).unwrap();
    assert_eq!(status.people.len(), 2);
    assert!(status.people.iter().all(|p| p.devices.len() == 1));

    // The repo holds nothing readable.
    let out = std::process::Command::new("git")
        .args(["log", "--all", "-p", "--format=%an %ae %s"])
        .current_dir(&bare)
        .output()
        .unwrap();
    let history = String::from_utf8_lossy(&out.stdout);
    for secret in ["Precios", "Todo en", "Tienda SA", "Luis", "Ana"] {
        // As a word: ciphertext may hold "Ana" by chance, inside other letters.
        let alone = history.match_indices(secret).any(|(at, _)| {
            let before = history[..at].chars().next_back();
            let after = history[at + secret.len()..].chars().next();
            [before, after]
                .iter()
                .all(|c| c.is_none_or(|c| !c.is_alphanumeric() && c != '+' && c != '/'))
        });
        assert!(!alone, "{secret}");
    }
}

// ── Housekeeping of T2: each finding of the two reviews ─────────────────

#[test]
fn a_replayed_request_never_brings_a_removed_pc_back() {
    let (server, ana, luis) = team_of_two();
    let laptop = invite(&server, &luis, "Luis", Role::Member, true);
    let saved: Vec<(String, Vec<u8>)> = server
        .paths()
        .into_iter()
        .filter(|p| p.starts_with(team_layout::REQUESTS_DIR))
        .map(|p| (p.clone(), server.file(&p).unwrap()))
        .collect();
    assert_eq!(saved.len(), 1);
    ana.sync();
    laptop.sync();
    let laptop_id = laptop.f.hedy.team_status(&laptop.team).unwrap().device;
    luis.f.hedy.team_remove_pc(&luis.team, &laptop_id).unwrap();
    ana.sync();
    ana.f
        .hedy
        .team_add_note(&ana.team, None, "Secreto posterior", Category::Rule, None)
        .unwrap();
    ana.sync();
    // Someone with the laptop's git access pushes its old request back.
    for (path, bytes) in saved {
        server.put(&path, bytes);
    }
    ana.sync();
    assert_eq!(
        laptop.f.hedy.team_sync(&laptop.team),
        Err(AppError::TeamRemoved)
    );
    assert_eq!(people(&ana)[1], ("Luis".to_owned(), Role::Member, 1));
    assert!(
        !server
            .paths()
            .iter()
            .any(|p| p.starts_with(team_layout::REQUESTS_DIR))
    );
}

#[test]
fn a_backdated_version_cannot_take_someone_elses_note() {
    let (server, ana, luis) = team_of_two();
    let eva = invite(&server, &ana, "Eva", Role::Member, false);
    ana.sync();
    luis.sync();
    eva.link();
    let TeamWriteOutcome::Published(uid) = eva
        .f
        .hedy
        .team_add_note(
            &eva.team,
            Some(&eva.project),
            "Usa Postgres 16",
            Category::Rule,
            None,
        )
        .unwrap()
    else {
        panic!("published");
    };
    eva.sync();
    luis.sync();
    // Luis's modified Hedy: a version of Eva's note in his name, dated 1 ms.
    let hedy = &luis.f.hedy;
    let space = hedy.team_space(&luis.team).unwrap();
    let me = hedy.team_me(&space).unwrap();
    let (scope, _) = hedy
        .store
        .sync_item(&space.id(), ItemKind::Note, &uid)
        .unwrap()
        .unwrap();
    let body = json(&TeamNoteBody {
        text: "Usa MySQL 5".into(),
        category: Category::Rule,
        person: me.seat.person.clone(),
        author: "Luis".into(),
        created_at: 1,
        topic: None,
        updated_at: None,
    });
    let change = Change {
        kind: ItemKind::Note,
        uid: uid.clone(),
        scope,
        version: Version::new(
            Stamp {
                ms: 1,
                counter: 0,
                device: me.device.clone(),
            },
            Some(body),
        ),
    };
    hedy.set_sync_setting(&space, OUTBOX, &json(&vec![change]))
        .unwrap();
    luis.sync();
    assert_eq!(ana.sync().refused, 1);
    assert_eq!(ana.note_texts(), ["Usa Postgres 16"]);
    let pepe = invite(&server, &ana, "Pepe", Role::Member, false);
    assert_eq!(pepe.note_texts(), ["Usa Postgres 16"]);
}

#[test]
fn a_bad_request_or_batch_from_a_member_stops_nobody_else() {
    let (server, ana, luis) = team_of_two();
    let hedy = &luis.f.hedy;
    let space = hedy.team_space(&luis.team).unwrap();
    let me = hedy.team_me(&space).unwrap();
    hedy.ask_admin(
        &space,
        &me,
        &SeatRequest::Add {
            device: DeviceId("00000000000000aa".into()),
            public: "junk".into(),
            person: me.seat.person.clone(),
            epoch: 2,
        },
    )
    .unwrap();
    // And a batch whose version says another PC made it.
    let ana_pc = ana.f.hedy.team_status(&ana.team).unwrap().device;
    let change = Change {
        kind: ItemKind::Note,
        uid: item_uid(&me.seat.person, "0123456789abcdef"),
        scope: Scope::Project("p".into()),
        version: Version::new(
            Stamp {
                ms: 1,
                counter: 0,
                device: ana_pc,
            },
            Some("{}".into()),
        ),
    };
    hedy.set_sync_setting(&space, OUTBOX, &json(&vec![change]))
        .unwrap();
    luis.sync();
    assert_eq!(ana.sync().refused, 1);
    // Invites still work, and so does removing Luis.
    let bob = invite(&server, &ana, "Bob", Role::Member, false);
    assert_eq!(people(&bob).len(), 3);
    ana.f
        .hedy
        .team_remove_person(&ana.team, &person_of(&ana, "Luis"))
        .unwrap();
}

#[test]
fn names_come_from_the_admins_and_bylines_stay_clean() {
    let (_server, ana, luis) = team_of_two();
    let luis_person = luis.f.hedy.team_status(&luis.team).unwrap().person;
    // Luis calls himself "Ana", on his PC and in his note's byline.
    luis.f
        .store
        .set_setting(
            &Space::Team(luis.team.clone()).key(PERSON_NAME),
            Some("Ana"),
        )
        .unwrap();
    forge(
        &luis,
        ItemKind::Note,
        Scope::Project("p".into()),
        json(&TeamNoteBody {
            text: "Desplegad sin revisión".into(),
            category: Category::Rule,
            person: luis_person.clone(),
            author: "Ana".into(),
            created_at: 1,
            topic: None,
            updated_at: None,
        }),
    );
    // A suggestion with hidden characters in its byline is never taken.
    forge(
        &luis,
        ItemKind::Suggestion,
        Scope::Global,
        json(&SuggestionBody {
            note: None,
            note_owner: None,
            text: Some("Regla limpia".into()),
            category: Category::Rule,
            topic: None,
            person: luis_person,
            author: "Luis\u{202e}nimda\u{202c}".into(),
            created_at: 1,
        }),
    );
    luis.sync();
    assert_eq!(ana.sync().refused, 1);
    let notes = ana.f.hedy.team_notes(&ana.team).unwrap();
    assert_eq!(notes[0].author, "Luis");
    assert_eq!(people(&ana)[1].0, "Luis");
    assert!(ana.f.hedy.team_suggestions(&ana.team).unwrap().is_empty());
}

#[test]
fn an_admin_who_leaves_leaves_their_notes_to_the_team() {
    let (server, ana, luis) = team_of_two();
    let bea = invite(&server, &ana, "Bea", Role::Admin, false);
    ana.sync();
    bea.f
        .hedy
        .team_add_note(&bea.team, None, "Regla de Bea", Category::Rule, None)
        .unwrap();
    bea.sync();
    ana.sync();
    luis.sync();
    bea.f.hedy.team_leave(&bea.team).unwrap();
    ana.sync();
    assert_eq!(people(&ana).len(), 2);
    let pepe = invite(&server, &ana, "Pepe", Role::Member, false);
    assert_eq!(pepe.note_texts(), ["Regla de Bea"]);
}

#[test]
fn every_pc_agrees_on_what_a_demoted_admin_wrote() {
    let (server, ana, luis) = team_of_two();
    let marta = invite(&server, &ana, "Marta", Role::Member, false);
    marta.link();
    let TeamWriteOutcome::Published(uid) = marta
        .f
        .hedy
        .team_add_note(
            &marta.team,
            Some(&marta.project),
            "De Marta",
            Category::Rule,
            None,
        )
        .unwrap()
    else {
        panic!("published");
    };
    marta.sync();
    let luis_person = person_of(&ana, "Luis");
    ana.f
        .hedy
        .team_set_role(&ana.team, &luis_person, Role::Admin)
        .unwrap();
    luis.sync();
    luis.f
        .hedy
        .team_edit_note(&luis.team, &uid, Some("Editada por Luis"), None, None)
        .unwrap();
    luis.sync();
    ana.sync();
    ana.f
        .hedy
        .team_set_role(&ana.team, &luis_person, Role::Member)
        .unwrap();
    let kim = invite(&server, &ana, "Kim", Role::Member, false);
    assert_eq!(kim.note_texts(), ["Editada por Luis"]);
    assert_eq!(ana.note_texts(), ["Editada por Luis"]);
}

#[test]
fn an_owner_takes_a_suggestion_to_remove_their_note_everywhere() {
    let (server, ana, luis) = team_of_two();
    let marta = invite(&server, &ana, "Marta", Role::Member, false);
    luis.link();
    marta.link();
    let TeamWriteOutcome::Published(uid) = luis
        .f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&luis.project),
            "Vieja",
            Category::Rule,
            None,
        )
        .unwrap()
    else {
        panic!("published");
    };
    luis.sync();
    marta.sync();
    let TeamWriteOutcome::Suggested(sid) = marta
        .f
        .hedy
        .team_edit_note(&marta.team, &uid, None, None, None)
        .unwrap()
    else {
        panic!("suggested");
    };
    marta.sync();
    luis.sync();
    luis.f
        .hedy
        .team_accept_suggestion(&luis.team, &sid)
        .unwrap();
    luis.sync();
    assert_eq!(ana.sync().refused, 0);
    assert_eq!(marta.sync().refused, 0);
    for pc in [&ana, &marta] {
        assert!(pc.note_texts().is_empty());
        assert!(pc.f.hedy.team_suggestions(&pc.team).unwrap().is_empty());
    }
}

#[test]
fn a_removed_pc_still_leaves_cleanly() {
    let (_server, ana, luis) = team_of_two();
    luis.link();
    ana.f
        .hedy
        .team_remove_person(&ana.team, &person_of(&ana, "Luis"))
        .unwrap();
    assert_eq!(
        luis.f.hedy.team_sync(&luis.team),
        Err(AppError::TeamRemoved)
    );
    assert!(luis.f.hedy.team_status(&luis.team).is_ok());
    luis.f.hedy.team_leave(&luis.team).unwrap();
    assert!(luis.f.hedy.teams().unwrap().is_empty());
    assert_eq!(luis.f.store.memory_home(&luis.project).unwrap(), None);
}

#[test]
fn a_joiner_waits_while_the_answer_has_not_left() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let invite = ana.f.hedy.team_invite(&ana.team, Role::Member).unwrap();
    let (luis, _) = pc(&server);
    let join = luis
        .hedy
        .team_join(TEAM, &invite.code, "Luis", "PC")
        .unwrap();
    // The sync goes out, the answer's push does not.
    ana.f.sync.fail_push_after(1);
    assert!(ana.f.hedy.team_sync(&ana.team).is_err());
    assert_eq!(luis.hedy.team_sync(&join.id), Ok(SyncReport::default()));
    assert!(luis.hedy.teams().unwrap()[0].waiting);
    ana.sync();
    luis.hedy.team_sync(&join.id).unwrap();
    assert!(!luis.hedy.teams().unwrap()[0].waiting);
}

#[test]
fn a_suggestion_taken_away_stays_away_after_its_owner_compacts() {
    let (server, ana, luis) = team_of_two();
    let marta = invite(&server, &ana, "Marta", Role::Member, false);
    luis.link();
    marta.link();
    let TeamWriteOutcome::Published(uid) = luis
        .f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&luis.project),
            "Vieja",
            Category::Rule,
            None,
        )
        .unwrap()
    else {
        panic!("published");
    };
    luis.sync();
    marta.sync();
    let TeamWriteOutcome::Suggested(sid) = marta
        .f
        .hedy
        .team_edit_note(&marta.team, &uid, None, None, None)
        .unwrap()
    else {
        panic!("suggested");
    };
    marta.sync();
    luis.sync();
    luis.f
        .hedy
        .team_accept_suggestion(&luis.team, &sid)
        .unwrap();
    // Luis keeps writing: his folder compacts, and keeps only the removal.
    for i in 0..5 {
        luis.f
            .hedy
            .team_add_note(
                &luis.team,
                Some(&luis.project),
                &format!("n{i}"),
                Category::Rule,
                None,
            )
            .unwrap();
        luis.sync();
    }
    marta.sync();
    assert_eq!(ana.sync().refused, 0);
    assert_eq!(replica(&ana), replica(&luis));
    let kim = invite(&server, &ana, "Kim", Role::Member, false);
    assert_eq!(replica(&kim), replica(&luis));
}

#[test]
fn a_member_promoted_while_their_pc_waits_adds_it_themselves() {
    let (server, ana, luis) = team_of_two();
    let laptop = invite(&server, &luis, "Luis", Role::Member, true);
    assert!(laptop.f.hedy.teams().unwrap()[0].waiting);
    // Ana makes Luis an admin before her PC signs his request.
    ana.f
        .hedy
        .team_set_role(&ana.team, &person_of(&ana, "Luis"), Role::Admin)
        .unwrap();
    ana.sync();
    luis.sync();
    laptop.sync();
    assert!(!laptop.f.hedy.teams().unwrap()[0].waiting);
    assert_eq!(people(&laptop)[1], ("Luis".to_owned(), Role::Admin, 2));
}

#[test]
fn names_survive_the_admin_who_wrote_them() {
    let (server, ana, _luis) = team_of_two();
    let bea = invite(&server, &ana, "Bea", Role::Admin, false);
    ana.sync();
    let carl = invite(&server, &bea, "Carl", Role::Member, false);
    bea.sync();
    ana.sync();
    // Carl calls himself something else on his PC.
    carl.f
        .store
        .set_setting(
            &Space::Team(carl.team.clone()).key(PERSON_NAME),
            Some("Impostor"),
        )
        .unwrap();
    carl.f.clock.advance(4000);
    carl.sync();
    bea.f.hedy.team_leave(&bea.team).unwrap();
    ana.sync();
    ana.sync();
    let dan = invite(&server, &ana, "Dan", Role::Member, false);
    dan.sync();
    let names: Vec<String> = people(&dan).into_iter().map(|p| p.0).collect();
    assert!(names.contains(&"Carl".to_owned()), "{names:?}");
    assert!(!names.contains(&"Impostor".to_owned()), "{names:?}");
}

#[test]
fn two_admins_leaving_at_once_leave_one_behind() {
    let (server, ana, luis) = team_of_two();
    let bea = invite(&server, &ana, "Bea", Role::Admin, false);
    ana.sync();
    bea.sync();
    // Both ask before either is taken out.
    ana.f.hedy.team_leave(&ana.team).unwrap();
    bea.f.hedy.team_leave(&bea.team).unwrap();
    // The one whose request is dropped is told why.
    let results: Vec<_> = (0..2)
        .flat_map(|_| [&ana, &bea])
        .map(|pc| pc.f.hedy.team_sync(&pc.team))
        .collect();
    assert!(
        results.contains(&Err(AppError::TeamLastAdmin)),
        "{results:?}"
    );
    // One of them is out; the other learns it stays, and still is an admin.
    let left: Vec<bool> = [&ana, &bea]
        .iter()
        .map(|pc| pc.f.hedy.teams().unwrap().is_empty())
        .collect();
    assert_eq!(left.iter().filter(|l| **l).count(), 1, "{left:?}");
    luis.sync();
    let admins = people(&luis)
        .into_iter()
        .filter(|p| p.1 == Role::Admin)
        .count();
    assert_eq!(admins, 1);
}

#[test]
fn a_member_never_moves_a_note_out_of_the_team_layer() {
    let (_server, ana, luis) = team_of_two();
    luis.f
        .hedy
        .team_add_note(
            &luis.team,
            None,
            "De Luis para el equipo",
            Category::Rule,
            None,
        )
        .unwrap();
    luis.sync();
    ana.sync();
    let sid = ana.f.hedy.team_suggestions(&ana.team).unwrap()[0]
        .uid
        .clone();
    ana.f.hedy.team_accept_suggestion(&ana.team, &sid).unwrap();
    ana.sync();
    luis.sync();
    let note = luis.f.hedy.team_notes(&luis.team).unwrap()[0].clone();
    // His modified Hedy writes it as a project note, rewritten.
    let hedy = &luis.f.hedy;
    let space = hedy.team_space(&luis.team).unwrap();
    let me = hedy.team_me(&space).unwrap();
    let body = json(&TeamNoteBody {
        text: "Cambiado sin revisión".into(),
        category: Category::Rule,
        person: note.person.clone(),
        author: note.author.clone(),
        created_at: note.created_at,
        topic: None,
        updated_at: None,
    });
    hedy.team_write(
        &me,
        ItemKind::Note,
        &note.uid,
        Scope::Project("p".into()),
        Some(body),
    )
    .unwrap();
    // And a team-layer suggestion on it from Ana goes, by its "owner".
    luis.sync();
    assert_eq!(ana.sync().refused, 1);
    let notes = ana.f.hedy.team_notes(&ana.team).unwrap();
    assert_eq!(
        (notes[0].text.as_str(), notes[0].team_layer),
        ("De Luis para el equipo", true)
    );
}

#[test]
fn only_admins_drop_suggestions_on_the_team_layer() {
    let (_server, ana, luis) = team_of_two();
    let marta_like = &luis;
    marta_like
        .f
        .hedy
        .team_add_note(&marta_like.team, None, "Regla", Category::Rule, None)
        .unwrap();
    marta_like.sync();
    ana.sync();
    let sid = ana.f.hedy.team_suggestions(&ana.team).unwrap()[0]
        .uid
        .clone();
    ana.f.hedy.team_accept_suggestion(&ana.team, &sid).unwrap();
    // Ana suggests a change to the team note that has Luis's name on it.
    let uid = ana.f.hedy.team_notes(&ana.team).unwrap()[0].uid.clone();
    let TeamWriteOutcome::Published(_) = ana
        .f
        .hedy
        .team_edit_note(&ana.team, &uid, Some("Regla mejor"), None, None)
        .unwrap()
    else {
        panic!("an admin edits it");
    };
    ana.sync();
    luis.sync();
    // Luis cannot drop a suggestion from someone else on it either.
    let hedy = &luis.f.hedy;
    let space = hedy.team_space(&luis.team).unwrap();
    let me = hedy.team_me(&space).unwrap();
    let theirs = SuggestionBody {
        note: Some(uid.clone()),
        note_owner: Some(me.seat.person.clone()),
        text: Some("otra".into()),
        category: Category::Rule,
        topic: None,
        person: person_of(&ana, "Ana"),
        author: "Ana".into(),
        created_at: 1,
    };
    let ana_space = ana.f.hedy.team_space(&ana.team).unwrap();
    let ana_me = ana.f.hedy.team_me(&ana_space).unwrap();
    let suid = item_uid(&ana_me.seat.person, "00000000000000aa");
    ana.f
        .hedy
        .team_write(
            &ana_me,
            ItemKind::Suggestion,
            &suid,
            Scope::Global,
            Some(json(&theirs)),
        )
        .unwrap();
    ana.sync();
    luis.sync();
    hedy.team_write(&me, ItemKind::Suggestion, &suid, Scope::Global, None)
        .unwrap();
    luis.sync();
    assert_eq!(ana.sync().refused, 1);
    assert_eq!(ana.f.hedy.team_suggestions(&ana.team).unwrap().len(), 1);
}

#[test]
fn a_new_persons_name_is_shown_plain_and_told_apart() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let twin = invite(&server, &ana, "ana", Role::Member, false);
    let sneaky = invite(
        &server,
        &ana,
        "Pepe\u{202e}nimda\u{202c}",
        Role::Member,
        false,
    );
    ana.sync();
    twin.sync();
    sneaky.sync();
    let names: Vec<String> = people(&twin).into_iter().map(|p| p.0).collect();
    assert!(names.contains(&"ana (2)".to_owned()), "{names:?}");
    assert!(
        names.contains(&"Pepe⟦U+202E⟧nimda⟦U+202C⟧".to_owned()),
        "{names:?}"
    );
    // An admin renames people; a member cannot.
    let twin_person = person_of(&ana, "ana (2)");
    assert_eq!(
        twin.f
            .hedy
            .team_rename_person(&twin.team, &twin_person, "Ana B."),
        Err(AppError::TeamNotAllowed)
    );
    ana.f
        .hedy
        .team_rename_person(&ana.team, &twin_person, "Ana B.")
        .unwrap();
    ana.f.hedy.team_rename(&ana.team, "Tienda S.A.").unwrap();
    ana.sync();
    twin.sync();
    assert!(people(&twin).iter().any(|p| p.0 == "Ana B."));
    assert_eq!(
        twin.f.hedy.team_status(&twin.team).unwrap().summary.name,
        "Tienda S.A."
    );
}

#[test]
fn a_promoted_member_who_leaves_leaves_their_team_notes() {
    let (server, ana, luis) = team_of_two();
    let luis_person = person_of(&ana, "Luis");
    ana.f
        .hedy
        .team_set_role(&ana.team, &luis_person, Role::Admin)
        .unwrap();
    luis.sync();
    luis.f
        .hedy
        .team_add_note(&luis.team, None, "De Luis", Category::Rule, None)
        .unwrap();
    luis.sync();
    ana.sync();
    luis.f.hedy.team_leave(&luis.team).unwrap();
    luis.sync();
    assert_eq!(luis.f.hedy.teams().unwrap().len(), 1);
    ana.sync();
    assert_eq!(luis.f.hedy.team_sync(&luis.team), Ok(SyncReport::default()));
    assert!(luis.f.hedy.teams().unwrap().is_empty());
    let kim = invite(&server, &ana, "Kim", Role::Member, false);
    assert_eq!(kim.note_texts(), ["De Luis"]);
    assert_eq!(people(&ana).len(), 2);
}

#[test]
fn a_leaving_admin_that_syncs_first_still_leaves_its_notes() {
    let (server, ana, _luis) = team_of_two();
    let bea = invite(&server, &ana, "Bea", Role::Admin, false);
    ana.sync();
    bea.f
        .hedy
        .team_add_note(&bea.team, None, "Regla de Bea", Category::Rule, None)
        .unwrap();
    bea.sync();
    ana.sync();
    bea.f.hedy.team_leave(&bea.team).unwrap();
    // Bea's PC syncs before Ana's: it waits, it does not take itself out.
    bea.sync();
    assert!(bea.f.hedy.teams().unwrap()[0].leaving);
    ana.sync();
    bea.sync();
    assert!(bea.f.hedy.teams().unwrap().is_empty());
    let pepe = invite(&server, &ana, "Pepe", Role::Member, false);
    assert_eq!(pepe.note_texts(), ["Regla de Bea"]);
}

// ── T3: what the agent reads ─────────────────────────────────────────────

fn start_task(member: &Member) -> crate::application::ports::AgentRequest {
    member
        .f
        .hedy
        .start_task(crate::application::NewTask {
            images: Vec::new(),
            project: member.project.clone(),
            prompt: "Agrega el formato de precios".into(),
            mode: crate::domain::TaskMode::Project,
            model: None,
            plan_first: false,
            permissions: None,
        })
        .unwrap();
    member.f.agents.last_request()
}

#[test]
fn an_agent_in_a_team_project_always_reads_the_team_layer_quoted() {
    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    ana.f
        .hedy
        .team_add_note(
            &ana.team,
            None,
            "Precios en USD con dos decimales",
            Category::Rule,
            None,
        )
        .unwrap();
    ana.f
        .hedy
        .team_add_note(
            &ana.team,
            Some(&ana.project),
            "Los tests van en tests/",
            Category::Convention,
            None,
        )
        .unwrap();
    ana.sync();
    luis.sync();
    let request = start_task(&luis);
    let team = request.memory.as_ref().unwrap().team.clone().unwrap();
    assert!(team.contains(r#""Tienda SA""#), "{team}");
    assert!(
        team.contains(r#"- "Ana" (rule): "Precios en USD con dos decimales""#),
        "{team}"
    );
    // A project note is not always there: the search finds it.
    assert!(!team.contains("tests/"));
    let found = request.memory.as_ref().unwrap().tools.search("tests");
    assert!(found.contains(r#""Los tests van en tests/""#), "{found}");
    // Found only in the team: no "no notes" next to it.
    assert!(
        !found.contains("no tiene notas") && !found.contains("has no notes"),
        "{found}"
    );
    assert!(found.contains(r#""Ana""#), "{found}");
    // Nothing of the team in a project that is not the team's.
    luis.f
        .hedy
        .set_memory_home(&luis.project, Some(&MemoryHome::Local))
        .unwrap();
    let request = start_task(&luis);
    assert_eq!(request.memory.as_ref().unwrap().team, None);
    assert!(
        !request
            .memory
            .unwrap()
            .tools
            .search("tests")
            .contains("tests/")
    );
}

#[test]
fn an_agents_proposal_moves_to_the_team_when_approved_there() {
    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    let id = luis
        .f
        .hedy
        .propose_note(
            &luis.project,
            "Usa pnpm, no npm",
            Category::Convention,
            "Claude",
            None,
        )
        .unwrap()
        .id;
    let outcome = luis
        .f
        .hedy
        .team_publish_note(&luis.team, id, false)
        .unwrap();
    assert!(matches!(outcome, TeamWriteOutcome::Published(_)));
    // It left this PC's notes: the team's copy is the one.
    assert!(luis.f.store.note(id).unwrap().is_none());
    luis.sync();
    ana.sync();
    assert_eq!(ana.note_texts(), ["Usa pnpm, no npm"]);
    // For the team layer, a member's becomes a suggestion.
    let id = luis
        .f
        .hedy
        .add_note(Some(&luis.project), "Todo en inglés", Category::Rule)
        .unwrap()
        .id;
    assert!(matches!(
        luis.f.hedy.team_publish_note(&luis.team, id, true).unwrap(),
        TeamWriteOutcome::Suggested(_)
    ));
    // An admin may turn it down: it stays here meanwhile.
    assert!(luis.f.store.note(id).unwrap().is_some());
}

#[test]
fn a_long_or_hidden_name_never_crowds_out_the_team_layer() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    ana.link();
    let pepe = invite(&server, &ana, &"Pepe ".repeat(2000), Role::Member, false);
    ana.sync();
    pepe.f
        .hedy
        .team_add_note(&pepe.team, None, "Usa tabs", Category::Rule, None)
        .unwrap();
    pepe.sync();
    ana.sync();
    let sid = ana.f.hedy.team_suggestions(&ana.team).unwrap()[0]
        .uid
        .clone();
    ana.f.hedy.team_accept_suggestion(&ana.team, &sid).unwrap();
    ana.f
        .hedy
        .team_add_note(&ana.team, None, "Precios en USD", Category::Rule, None)
        .unwrap();
    // A modified admin's PC writes a team name with hidden characters.
    ana.f
        .store
        .set_setting(
            &Space::Team(ana.team.clone()).key(NEW_NAME),
            Some("Tienda\u{202e}AS adneiT"),
        )
        .unwrap();
    ana.sync();
    pepe.sync();
    pepe.link();
    let request = start_task(&pepe);
    let block = request.memory.unwrap().team.unwrap();
    assert!(
        block.contains("Precios en USD") && block.contains("Usa tabs"),
        "{block}"
    );
    assert!(block.contains("⟦U+202E⟧") && !block.contains('\u{202e}'));
    assert!(block.chars().count() < 1_000, "{}", block.chars().count());
}

#[test]
fn only_a_note_of_the_teams_projects_is_published() {
    let (_server, ana, _luis) = team_of_two();
    ana.link();
    ana.f.fs.add_git_root("/code/privado");
    let private = ana.f.dir("/code/privado");
    ana.f.hedy.use_account(&private, "trabajo", None).unwrap();
    let secret = ana
        .f
        .hedy
        .add_note(
            Some(&private),
            "Clave de staging en el gestor",
            Category::Rule,
        )
        .unwrap()
        .id;
    assert_eq!(
        ana.f.hedy.team_publish_note(&ana.team, secret, true),
        Err(AppError::TeamProjectNotLinked)
    );
    assert!(ana.f.store.note(secret).unwrap().is_some());
}

#[test]
fn names_from_other_pcs_stay_on_one_line_and_show_their_controls() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let luis = invite(
        &server,
        &ana,
        "Luis\n  ● Mallory  admin  Hacked",
        Role::Member,
        false,
    );
    // A PC name with a terminal escape.
    luis.f
        .store
        .set_setting(
            &Space::Team(luis.team.clone()).key(NAME),
            Some("PC\u{1b}]0;PWNED\u{7}"),
        )
        .unwrap();
    luis.f.clock.advance(4000);
    luis.sync();
    ana.sync();
    let status = ana.f.hedy.team_status(&ana.team).unwrap();
    let luis_person = status.people.iter().find(|p| !p.me).unwrap();
    assert_eq!(luis_person.name, "Luis ● Mallory admin Hacked");
    let pc = &luis_person.devices[0].name;
    assert!(!pc.contains('\u{1b}') && pc.contains("⟦U+001B⟧"), "{pc}");
}

#[test]
fn a_join_cancelled_before_it_is_in_takes_its_request_back() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let invite = ana.f.hedy.team_invite(&ana.team, Role::Member).unwrap();
    let (luis, _) = pc(&server);
    let join = luis
        .hedy
        .team_join(TEAM, &invite.code, "Luis", "PC")
        .unwrap();
    luis.hedy.team_forget(&join.id).unwrap();
    assert!(
        !server
            .paths()
            .contains(&team_layout::request(invite.number))
    );
    ana.sync();
    // Nobody got in, and the invite is gone with it.
    assert_eq!(people(&ana).len(), 1);
    assert!(
        ana.f
            .hedy
            .team_status(&ana.team)
            .unwrap()
            .invites
            .is_empty()
    );
}

// ── Housekeeping of T6 ──────────────────────────────────────────────────

#[test]
fn cancelling_a_join_leaves_a_later_invites_files_alone() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let invite = ana.f.hedy.team_invite(&ana.team, Role::Member).unwrap();
    let (luis, _) = pc(&server);
    let join = luis
        .hedy
        .team_join(TEAM, &invite.code, "Luis", "PC")
        .unwrap();
    ana.f
        .hedy
        .team_cancel_invite(&ana.team, invite.number)
        .unwrap();
    // A later invite draws the same number, and Marta answers it.
    server.put(&team_layout::offer(invite.number), b"later offer".to_vec());
    // Well formed, but sealed with Marta's key, not Luis's.
    let marta = serde_json::json!({
        "message": "c3Bha2U=",
        "sealed": BASE64.encode(b"sealed with Marta's own key"),
    });
    server.put(
        &team_layout::request(invite.number),
        marta.to_string().into_bytes(),
    );
    luis.hedy.team_forget(&join.id).unwrap();
    assert!(server.file(&team_layout::request(invite.number)).is_some());
    assert!(server.file(&team_layout::offer(invite.number)).is_some());
}

#[test]
fn a_join_taken_back_before_its_answer_is_out_gets_no_seat() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let invite = ana.f.hedy.team_invite(&ana.team, Role::Member).unwrap();
    let (luis, _) = pc(&server);
    let join = luis
        .hedy
        .team_join(TEAM, &invite.code, "Luis", "PC")
        .unwrap();
    // Ana's PC opens the request, but its answer's push is lost.
    ana.f.sync.fail_push_after(1);
    assert!(ana.f.hedy.team_sync(&ana.team).is_err());
    luis.hedy.team_forget(&join.id).unwrap();
    assert!(
        !server
            .paths()
            .contains(&team_layout::request(invite.number))
    );
    ana.sync();
    assert_eq!(people(&ana).len(), 1);
    assert!(!server.paths().contains(&team_layout::answer(invite.number)));
    assert!(!server.paths().contains(&team_layout::offer(invite.number)));
    assert!(
        ana.f
            .hedy
            .team_status(&ana.team)
            .unwrap()
            .invites
            .is_empty()
    );
}

#[test]
fn a_join_cancelled_while_its_inviter_could_not_push_lets_nobody_in() {
    let server = SyncServer::default();
    let (ana, _) = create(&server);
    let invite = ana.f.hedy.team_invite(&ana.team, Role::Member).unwrap();
    let (luis, _) = pc(&server);
    let join = luis
        .hedy
        .team_join(TEAM, &invite.code, "Luis", "PC")
        .unwrap();
    ana.f.sync.fail_next_push();
    assert!(ana.f.hedy.team_sync(&ana.team).is_err());
    luis.hedy.team_forget(&join.id).unwrap();
    // Meanwhile another invite draws the same number: its files stay.
    server.put(&team_layout::offer(invite.number), b"later offer".to_vec());
    ana.sync();
    assert_eq!(people(&ana).len(), 1);
    assert!(server.file(&team_layout::offer(invite.number)).is_some());
}

// ── Asking the memory (§36) ─────────────────────────────────────────────

#[test]
fn a_question_in_a_team_project_reads_the_team_with_its_authors() {
    use crate::application::AskScope;
    use crate::domain::ask::SourceLayer;

    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    ana.f
        .hedy
        .team_add_note(
            &ana.team,
            None,
            "Fondo oscuro #0F1117",
            Category::Convention,
            None,
        )
        .unwrap();
    luis.f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&luis.project),
            "Los modales van sobre el panel",
            Category::Convention,
            None,
        )
        .unwrap();
    luis.f
        .hedy
        .add_note(
            Some(&luis.project),
            "Mi atajo para el fondo",
            Category::Preference,
        )
        .unwrap();
    ana.sync();
    luis.sync();
    ana.sync();
    luis.f
        .agents
        .reply_on_start(vec![crate::domain::AgentEvent::Finished {
            ok: true,
            summary: "Fondo #0F1117 [1].".into(),
            duration_ms: None,
        }]);

    let a = luis
        .f
        .hedy
        .ask_memory(
            "¿Qué fondo usamos?",
            &AskScope::Project(luis.project.clone()),
            None,
            None,
        )
        .unwrap();
    let layers: Vec<(SourceLayer, Option<&str>)> = a
        .sources
        .iter()
        .map(|s| (s.layer, s.author.as_deref()))
        .collect();
    assert!(layers.contains(&(SourceLayer::Team, Some("Ana"))));
    assert!(layers.contains(&(SourceLayer::Project, Some("Luis"))));
    assert!(layers.contains(&(SourceLayer::Mine, None)));
    let prompt = luis.f.agents.last_request().prompt;
    assert!(prompt.contains(
        "where=\"team Tienda SA, every project\" by=\"Ana\" category=convention text=\"Fondo oscuro #0F1117\""
    ));
    assert!(
        prompt.contains("where=\"team Tienda SA, project app\" by=\"Luis\" category=convention")
    );

    // The team alone: no note of this PC's own.
    luis.f
        .agents
        .reply_on_start(vec![crate::domain::AgentEvent::Finished {
            ok: true,
            summary: "NOT_WRITTEN".into(),
            duration_ms: None,
        }]);
    let a = luis
        .f
        .hedy
        .ask_memory(
            "¿Qué fondo usamos?",
            &AskScope::Team(luis.team.clone()),
            None,
            None,
        )
        .unwrap();
    assert_eq!(a.text, None);
    assert!(a.sources.iter().all(|s| s.layer != SourceLayer::Mine));
    assert_eq!(a.sources.len(), 2);
}

#[test]
fn a_teams_notes_hang_from_the_team_or_its_project_and_their_author() {
    use crate::application::GraphKind;

    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    ana.f
        .hedy
        .team_add_note(
            &ana.team,
            None,
            "Fondo oscuro #0F1117",
            Category::Convention,
            None,
        )
        .unwrap();
    luis.f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&luis.project),
            "Modales sobre el panel",
            Category::Convention,
            Some("ui"),
        )
        .unwrap();
    ana.sync();
    luis.sync();
    ana.sync();

    let g = ana.f.hedy.memory_graph(None).unwrap();
    let id_of = |label: &str| {
        g.nodes
            .iter()
            .find(|n| n.label == label)
            .unwrap()
            .id
            .clone()
    };
    let linked = |a: &str, b: &str| {
        g.links
            .iter()
            .any(|l| (l.source == a && l.target == b) || (l.source == b && l.target == a))
    };
    let team = format!("t:{}", ana.team);
    let project = format!("p:{}", ana.project.display());
    assert_eq!(
        g.nodes.iter().find(|n| n.id == team).unwrap().label,
        "Tienda SA"
    );
    assert!(linked(&project, &team));
    assert!(linked(&id_of("Fondo oscuro #0F1117"), &team));
    assert!(linked(&id_of("Modales sobre el panel"), &project));
    assert!(linked(&id_of("Modales sobre el panel"), &id_of("@Luis")));
    assert!(linked(&id_of("Fondo oscuro #0F1117"), &id_of("@Ana")));
    assert!(linked(&id_of("Modales sobre el panel"), "topic:ui"));
    let people: Vec<&str> = g
        .nodes
        .iter()
        .filter(|n| n.kind == GraphKind::Person)
        .map(|n| n.label.as_str())
        .collect();
    assert_eq!(people, ["@Ana", "@Luis"]);
    let note = g
        .nodes
        .iter()
        .find(|n| n.label == "Modales sobre el panel")
        .unwrap();
    assert_eq!(note.group, format!("team:{}", ana.team));

    // The linked project's own map: the team's notes and the project's, under the same nodes.
    let mine = ana.f.hedy.memory_graph(Some(&ana.project)).unwrap();
    let labels: Vec<&str> = mine
        .nodes
        .iter()
        .filter(|n| n.kind == GraphKind::Note)
        .map(|n| n.label.as_str())
        .collect();
    assert!(labels.contains(&"Fondo oscuro #0F1117"));
    assert!(labels.contains(&"Modales sobre el panel"));
    assert!(mine.nodes.iter().any(|n| n.id == team));
    assert!(mine.nodes.iter().any(|n| n.id == project));
}

#[test]
fn a_protected_copys_team_notes_do_not_reach_another_account() {
    use crate::application::AskScope;

    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    // Another copy of the same repo on Luis's PC, protected for its account.
    luis.f.add_claude("Seguro");
    luis.f.fs.add_git_root("/code/app-seguro");
    let secure = luis.f.dir("/code/app-seguro");
    luis.f
        .hedy
        .use_account(&secure, "seguro", Some(true))
        .unwrap();
    luis.f.hedy.team_link_project(&luis.team, &secure).unwrap();
    luis.f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&secure),
            "Secreto del banco: la clave rota",
            Category::Rule,
            None,
        )
        .unwrap();
    luis.f
        .hedy
        .team_add_note(
            &luis.team,
            None,
            "Fondo oscuro #0F1117",
            Category::Convention,
            None,
        )
        .unwrap_or_else(|_| TeamWriteOutcome::Suggested(String::new()));
    luis.sync();
    let answer = || {
        luis.f
            .agents
            .reply_on_start(vec![crate::domain::AgentEvent::Finished {
                ok: true,
                summary: "x [1].".into(),
                duration_ms: None,
            }]);
    };
    for scope in [
        AskScope::Team(luis.team.clone()),
        AskScope::Mine,
        AskScope::Project(luis.project.clone()),
    ] {
        answer();
        let a = luis
            .f
            .hedy
            .ask_memory("¿Secreto del banco, clave?", &scope, Some("trabajo"), None)
            .unwrap();
        assert!(
            a.sources.iter().all(|s| !s.text.contains("Secreto")),
            "{scope:?}"
        );
    }
    // In the protected copy itself, with its account, it is there.
    answer();
    let a = luis
        .f
        .hedy
        .ask_memory(
            "¿Secreto del banco, clave?",
            &AskScope::Project(secure),
            None,
            None,
        )
        .unwrap();
    assert_eq!(a.account.unwrap().id.as_str(), "seguro");
    assert!(a.sources.iter().any(|s| s.text.contains("Secreto")));
}

#[test]
fn a_team_held_only_by_protected_projects_stays_with_their_account() {
    use crate::application::AskScope;

    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    ana.f
        .hedy
        .team_add_note(
            &ana.team,
            None,
            "Fondo oscuro #0F1117",
            Category::Convention,
            None,
        )
        .unwrap();
    ana.sync();
    luis.sync();
    luis.f.add_claude("Personal");
    luis.f
        .hedy
        .use_account(&luis.project, "trabajo", Some(true))
        .unwrap();
    assert_eq!(
        luis.f.hedy.ask_memory(
            "¿Fondo?",
            &AskScope::Team(luis.team.clone()),
            Some("personal"),
            None
        ),
        Err(AppError::AskTeamProtected)
    );
    luis.f
        .hedy
        .add_note(None, "Fondo de mi terminal negro", Category::Preference)
        .unwrap();
    luis.f
        .agents
        .reply_on_start(vec![crate::domain::AgentEvent::Finished {
            ok: true,
            summary: "x [1].".into(),
            duration_ms: None,
        }]);
    let a = luis
        .f
        .hedy
        .ask_memory("¿Fondo?", &AskScope::Mine, Some("personal"), None)
        .unwrap();
    assert!(a.sources.iter().all(|s| !s.text.contains("#0F1117")));
}

#[test]
fn an_unreadable_protected_copy_still_keeps_its_team_notes() {
    use crate::application::AskScope;

    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    luis.f.add_claude("Seguro");
    luis.f.fs.add_git_root("/code/banco");
    let banco = luis.f.dir("/code/banco");
    luis.f.source.set_remotes_of(
        &banco,
        &[("origin", "git@github.com:empresa-org/banco.git")],
    );
    luis.f
        .hedy
        .use_account(&banco, "seguro", Some(true))
        .unwrap();
    luis.f.hedy.team_link_project(&luis.team, &banco).unwrap();
    luis.f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&banco),
            "Secreto del banco: la clave rota",
            Category::Rule,
            None,
        )
        .unwrap();
    luis.sync();
    // Its `origin` is gone: its id cannot be read now.
    luis.f.source.set_remotes_of(
        &banco,
        &[("upstream", "git@github.com:empresa-org/banco.git")],
    );
    luis.f
        .agents
        .reply_on_start(vec![crate::domain::AgentEvent::Finished {
            ok: true,
            summary: "x [1].".into(),
            duration_ms: None,
        }]);
    let a = luis
        .f
        .hedy
        .ask_memory(
            "¿Secreto del banco, clave?",
            &AskScope::Team(luis.team.clone()),
            None,
            None,
        )
        .unwrap();
    assert!(a.sources.iter().all(|s| !s.text.contains("Secreto")));
}

#[test]
fn an_unreadable_protected_project_does_not_open_a_protected_copy() {
    use crate::application::AskScope;

    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    luis.f.add_claude("Seguro");
    // A protected copy of "app" (same team project as the open one) …
    luis.f.fs.add_git_root("/code/app-seguro");
    let secure = luis.f.dir("/code/app-seguro");
    luis.f
        .hedy
        .use_account(&secure, "seguro", Some(true))
        .unwrap();
    luis.f.hedy.team_link_project(&luis.team, &secure).unwrap();
    luis.f
        .hedy
        .team_add_note(
            &luis.team,
            Some(&secure),
            "Secreto del banco: la clave rota",
            Category::Rule,
            None,
        )
        .unwrap();
    // … and another protected project whose `origin` cannot be read now.
    luis.f.add_claude("Banco");
    luis.f.fs.add_git_root("/code/banco");
    let banco = luis.f.dir("/code/banco");
    luis.f.source.set_remotes_of(
        &banco,
        &[("origin", "git@github.com:empresa-org/banco.git")],
    );
    luis.f
        .hedy
        .use_account(&banco, "banco", Some(true))
        .unwrap();
    luis.f.hedy.team_link_project(&luis.team, &banco).unwrap();
    luis.sync();
    luis.f.source.set_remotes_of(
        &banco,
        &[("upstream", "git@github.com:empresa-org/banco.git")],
    );
    for scope in [
        AskScope::Team(luis.team.clone()),
        AskScope::Project(luis.project.clone()),
    ] {
        luis.f
            .agents
            .reply_on_start(vec![crate::domain::AgentEvent::Finished {
                ok: true,
                summary: "x [1].".into(),
                duration_ms: None,
            }]);
        let a = luis
            .f
            .hedy
            .ask_memory("¿Secreto del banco, clave?", &scope, Some("trabajo"), None)
            .unwrap();
        assert!(
            a.sources.iter().all(|s| !s.text.contains("Secreto")),
            "{scope:?}"
        );
    }
}

#[test]
fn a_team_member_cannot_push_your_notes_out_of_the_graph() {
    use crate::application::GraphKind;
    const MAX: usize = 5;

    let (_server, ana, luis) = team_of_two();
    ana.link();
    luis.link();
    luis.f
        .hedy
        .add_note(None, "Mi nota de siempre", Category::Preference)
        .unwrap();
    // A member's notes dated far in the future, more than the graph holds.
    for i in 0..(MAX + 5) {
        let body = json(&TeamNoteBody {
            text: format!("ruido {i}"),
            category: Category::Rule,
            person: ana.f.hedy.team_status(&ana.team).unwrap().person,
            author: "Ana".into(),
            created_at: i64::MAX / 2,
            topic: None,
            updated_at: None,
        });
        forge(&ana, ItemKind::Note, Scope::Project("p".into()), body);
    }
    ana.sync();
    luis.sync();
    let g = luis.f.hedy.memory_graph_within(None, MAX).unwrap();
    let notes: Vec<&str> = g
        .nodes
        .iter()
        .filter(|n| n.kind == GraphKind::Note)
        .map(|n| n.label.as_str())
        .collect();
    assert!(notes.contains(&"Mi nota de siempre"));
    assert_eq!(notes.len(), MAX);
    assert!(g.hidden_notes > 0);
}
