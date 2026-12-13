use crate::interoperability::{finish_resolution, take};
use crate::observed::{attackers, pass_pair, pay, reach, reach_action};
use crate::support::{cast, put, reject, scenario, stats};
use rustmage_core::{cards::*, engine::*};

const RG: Mana = [0, 0, 0, 1, 1, 0];
const UB: Mana = [0, 1, 1, 0, 0, 0];

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn cast_class(game: &mut Game, player: Player, name: &str, cost: Mana) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    game.state.players[player.index()].mana = cost;
    take(game, Action::AnnounceCast { card });
    pay(game);
    finish_resolution(game);
    assert_eq!(game.object_view(card).class_level, Some(1));
    assert_eq!(game.observe(player).players[player.index()].mana, [0; 6]);
    card
}

fn level(game: &mut Game, class: CardId, slot: u16, cost: Mana) {
    let player = game.actor().unwrap();
    let action = activate(class, slot);
    let mut short = cost;
    let pip = short.iter_mut().rfind(|amount| **amount > 0).unwrap();
    *pip -= 1;
    game.state.players[player.index()].mana = short;
    reject(game, action.clone());
    game.state.players[player.index()].mana = cost;
    take(game, action);
    pay(game);
    assert_eq!(game.observe(player).players[player.index()].mana, [0; 6]);
    finish_resolution(game);
    assert_eq!(game.object_view(class).class_level, Some(slot as u8 + 2));
}

fn main_phase(game: &mut Game, player: Player, step: Step) {
    reach(game, |view| {
        view.step == step
            && view.active == player
            && view.viewer == player
            && view.decision == "priority"
            && view.stack.is_empty()
    });
}

#[test]
fn bard_counters_only_its_controllers_legendary_creatures_and_reduces_only_matching_pips() {
    let p = Player::P1;
    let mut root = scenario(p);
    let class = cast_class(&mut root, p, "Bard Class", RG);

    let mut creatures = root.clone();
    let ordinary = put(&mut creatures, p, "Bear Cub", Zone::Hand);
    let legend = put(&mut creatures, p, "Targ Nar, Demon-Fang Gnoll", Zone::Hand);
    creatures.state.players[p.index()].mana = [0, 0, 0, 1, 2, 1];
    cast(&mut creatures, ordinary, None);
    finish_resolution(&mut creatures);
    assert_eq!(
        creatures
            .object_view(ordinary)
            .counters
            .get(CounterKind::PlusOne),
        0
    );
    creatures.state.players[p.index()].mana = RG;
    cast(&mut creatures, legend, None);
    finish_resolution(&mut creatures);
    assert_eq!(
        creatures
            .object_view(legend)
            .counters
            .get(CounterKind::PlusOne),
        1
    );
    assert_eq!(stats(&creatures, legend), (3, 3));

    let mut two_classes = root.clone();
    cast_class(&mut two_classes, p, "Bard Class", RG);
    let legend = put(
        &mut two_classes,
        p,
        "Targ Nar, Demon-Fang Gnoll",
        Zone::Hand,
    );
    two_classes.state.players[p.index()].mana = RG;
    cast(&mut two_classes, legend, None);
    finish_resolution(&mut two_classes);
    assert_eq!(
        two_classes
            .object_view(legend)
            .counters
            .get(CounterKind::PlusOne),
        2
    );

    level(&mut root, class, 0, RG);
    for (name, short, exact, creature_counter) in [
        (
            "Zariel, Archduke of Avernus",
            [0, 0, 0, 0, 0, 3],
            [0, 0, 0, 1, 0, 2],
            0,
        ),
        (
            "Varis, Silverymoon Ranger",
            [0, 0, 0, 0, 0, 2],
            [0, 0, 0, 0, 1, 1],
            1,
        ),
        ("Hand of Vecna", [0, 0, 0, 0, 0, 2], [0, 0, 0, 0, 0, 3], 0),
        ("Bear Cub", [0, 0, 0, 0, 0, 1], [0, 0, 0, 0, 1, 1], 0),
    ] {
        let mut branch = root.clone();
        let card = put(&mut branch, p, name, Zone::Hand);
        branch.state.players[p.index()].mana = short;
        reject(&mut branch, Action::AnnounceCast { card });
        branch.state.players[p.index()].mana = exact;
        take(&mut branch, Action::AnnounceCast { card });
        pay(&mut branch);
        assert_eq!(branch.observe(p).players[p.index()].mana, [0; 6], "{name}");
        finish_resolution(&mut branch);
        let entered = branch.object_view(card);
        assert_eq!(entered.zone, Zone::Battlefield, "{name}");
        assert_eq!(
            entered.counters.get(CounterKind::PlusOne),
            creature_counter,
            "{name}"
        );
        assert!(branch.observe(p).exile_permissions.is_empty());
    }
}

#[test]
fn bard_cast_trigger_exiles_two_face_up_and_grants_separate_normally_paid_plays_this_turn() {
    let p = Player::P0;
    let mut root = scenario(p);
    let class = cast_class(&mut root, p, "Bard Class", RG);
    level(&mut root, class, 0, RG);
    level(&mut root, class, 1, [0, 0, 0, 1, 1, 3]);
    let third = put(&mut root, p, "Island", Zone::Library);
    let land = put(&mut root, p, "Mountain", Zone::Library);
    let spell = put(&mut root, p, "Hobgoblin Captain", Zone::Library);
    let mut opponent = root.clone();
    main_phase(&mut opponent, p.other(), Step::Main1);
    let foreign = put(
        &mut opponent,
        p.other(),
        "Targ Nar, Demon-Fang Gnoll",
        Zone::Hand,
    );
    opponent.state.players[p.other().index()].mana = [0; 6];
    reject(&mut opponent, Action::AnnounceCast { card: foreign });
    opponent.state.players[p.other().index()].mana = RG;
    cast(&mut opponent, foreign, None);
    finish_resolution(&mut opponent);
    assert_eq!(
        opponent
            .object_view(foreign)
            .counters
            .get(CounterKind::PlusOne),
        0
    );
    assert!(opponent.observe(p).exile_permissions.is_empty());
    assert_eq!(opponent.object_view(spell).zone, Zone::Library);

    let nonlegend = put(&mut root, p, "Bear Cub", Zone::Hand);
    root.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut root, nonlegend, None);
    finish_resolution(&mut root);
    assert!(root.observe(p).exile_permissions.is_empty());
    assert_eq!(root.object_view(spell).zone, Zone::Library);

    let legend = put(&mut root, p, "Targ Nar, Demon-Fang Gnoll", Zone::Hand);
    assert_eq!(root.observe(p).players[p.index()].mana, [0; 6]);
    take(&mut root, Action::AnnounceCast { card: legend });
    pay(&mut root);
    let stack = reach(&mut root, |view| {
        view.decision == "priority" && view.stack.len() == 2
    })
    .stack;
    assert_eq!(stack[0].source().unwrap().object.card, legend);
    assert_eq!(stack[1].source().unwrap().object.card, class);
    pass_pair(&mut root);
    assert_eq!(root.object_view(legend).zone, Zone::Stack);
    let play_land = Action::PlayLand { card: land };
    let play_spell = Action::AnnounceExile { card: spell };
    reject(&mut root, play_land.clone());
    for viewer in [p, p.other()] {
        let view = root.observe(viewer);
        for card in [land, spell] {
            assert!(
                view.objects
                    .iter()
                    .any(|o| o.id == card && o.zone == Zone::Exile)
            );
            assert!(view.exile_permissions.iter().any(|grant| {
                grant.object == root.object_ref(card)
                    && grant.player == p
                    && grant.expiry == ExilePlayExpiry::Turn(view.turn)
            }));
        }
        assert!(view.objects.iter().all(|o| o.id != third));
        assert_eq!(view.exile_permissions.len(), 2);
    }
    finish_resolution(&mut root);

    let mut expired = root.clone();
    main_phase(&mut expired, p.other(), Step::Main1);
    main_phase(&mut expired, p, Step::Main1);
    expired.state.players[p.index()].mana = [8; 6];
    reject(&mut expired, play_spell.clone());
    reject(&mut expired, play_land.clone());
    assert!(expired.observe(p).exile_permissions.is_empty());
    assert_eq!(expired.object_view(spell).zone, Zone::Exile);
    assert_eq!(expired.object_view(land).zone, Zone::Exile);

    let remove = put(&mut root, p, "Disenchant", Zone::Hand);
    root.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    cast(&mut root, remove, Some(Target::Card(class)));
    finish_resolution(&mut root);
    assert_eq!(root.object_view(class).zone, Zone::Graveyard);
    root.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    reject(&mut root, play_spell.clone());
    root.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    take(&mut root, play_spell);
    pay(&mut root);
    finish_resolution(&mut root);
    assert_eq!(root.object_view(spell).zone, Zone::Battlefield);
    assert_eq!(root.observe(p).players[p.index()].mana, [0; 6]);
    take(&mut root, play_land);
    assert_eq!(root.object_view(land).zone, Zone::Battlefield);
    let extra_land = put(&mut root, p, "Forest", Zone::Hand);
    reject(&mut root, Action::PlayLand { card: extra_land });
}

#[test]
fn rogue_ignores_noncombat_damage_and_grants_menace_to_its_controllers_creatures_at_level_two() {
    let p = Player::P1;
    let mut root = scenario(p);
    let class = cast_class(&mut root, p, "Rogue Class", UB);
    let attacker = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let pinger = put(&mut root, p, "Thermo-Alchemist", Zone::Battlefield);
    let first = put(&mut root, p.other(), "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    take(
        &mut root,
        Action::Activate {
            card: pinger,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    finish_resolution(&mut root);
    assert_eq!(root.observe(p).players[p.other().index()].life, 19);
    assert!(root.observe(p).face_down_exile_links.is_empty());
    assert!(
        !root
            .object_view(attacker)
            .keywords
            .contains(Keywords::MENACE)
    );
    let block = |blocker| Action::Block { blocker, attacker };
    let mut level_one = root.clone();
    attackers(&mut level_one, &[attacker]);
    reach_action(&mut level_one, block(first));
    take(&mut level_one, block(first));
    take(&mut level_one, Action::FinishBlockers);
    main_phase(&mut level_one, p, Step::Main2);
    assert_eq!(level_one.observe(p).players[p.other().index()].life, 19);
    assert!(level_one.observe(p).face_down_exile_links.is_empty());

    level(&mut root, class, 0, [0, 1, 1, 0, 0, 1]);
    for (id, menace) in [
        (attacker, true),
        (pinger, true),
        (first, false),
        (second, false),
    ] {
        assert_eq!(
            root.object_view(id).keywords.contains(Keywords::MENACE),
            menace
        );
    }
    attackers(&mut root, &[attacker]);
    reach_action(&mut root, block(first));
    take(&mut root, block(first));
    reject(&mut root, Action::FinishBlockers);
    take(&mut root, block(second));
    take(&mut root, Action::FinishBlockers);
    main_phase(&mut root, p, Step::Main2);
    assert!(root.observe(p).face_down_exile_links.is_empty());
}

#[test]
fn rogue_remembers_each_combat_hit_and_keeps_the_original_look_separate_from_level_three_play() {
    let p = Player::P0;
    let owner = p.other();
    let mut root = scenario(p);
    let class = cast_class(&mut root, p, "Rogue Class", UB);
    let source = root.object_ref(class);
    let a = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut root, owner, "Mountain", Zone::Library);
    let spell = put(&mut root, owner, "Hobgoblin Captain", Zone::Library);
    let ours = put(&mut root, p, "Island", Zone::Library);
    attackers(&mut root, &[a, b]);
    main_phase(&mut root, p, Step::Main2);
    assert_eq!(root.observe(p).players[owner.index()].life, 16);
    assert_eq!(root.object_view(ours).zone, Zone::Library);
    let info = root.observe(p);
    let public = root.observe(owner);
    assert_eq!(info.face_down_exile_links, public.face_down_exile_links);
    assert_eq!(public.face_down_exile_links.len(), 2);
    assert_ne!(
        public.face_down_exile_links[0].marker,
        public.face_down_exile_links[1].marker
    );
    assert!(
        public
            .face_down_exile_links
            .iter()
            .all(|l| l.source == source && l.owner == owner)
    );
    assert!(public.linked_exile.is_empty());
    for id in [land, spell] {
        assert!(
            info.objects
                .iter()
                .any(|o| o.id == id && o.zone == Zone::Exile)
        );
        assert!(
            info.linked_exile
                .iter()
                .any(|l| l.source == source && l.exiled == root.object_ref(id))
        );
        assert!(public.objects.iter().all(|o| o.id != id));
    }
    let cast_spell = Action::AnnounceLinkedPaid {
        source,
        object: root.object_ref(spell),
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let play_land = Action::PlayLinkedPaidLand {
        source,
        object: root.object_ref(land),
        face: CastFace::Normal,
    };
    root.state.players[p.index()].mana = [8; 6];
    reject(&mut root, cast_spell.clone());
    reject(&mut root, play_land.clone());
    level(&mut root, class, 0, [0, 1, 1, 0, 0, 1]);
    root.state.players[p.index()].mana = [8; 6];
    reject(&mut root, cast_spell.clone());
    reject(&mut root, play_land.clone());
    level(&mut root, class, 1, [0, 1, 1, 0, 0, 2]);

    let mut paid = root.clone();
    paid.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut paid, cast_spell.clone());
    paid.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    take(&mut paid, cast_spell.clone());
    pay(&mut paid);
    finish_resolution(&mut paid);
    assert_eq!(paid.observe(p).players[p.index()].mana, [0; 6]);
    assert_eq!(paid.object_view(spell).owner, owner);
    assert_eq!(paid.object_view(spell).controller, p);
    assert_eq!(stats(&paid, spell), (3, 1));
    assert_eq!(paid.observe(owner).face_down_exile_links.len(), 1);
    take(&mut paid, play_land.clone());
    assert_eq!(paid.object_view(land).owner, owner);
    assert_eq!(paid.object_view(land).controller, p);
    assert!(paid.observe(owner).face_down_exile_links.is_empty());
    let extra_land = put(&mut paid, p, "Island", Zone::Hand);
    reject(&mut paid, Action::PlayLand { card: extra_land });

    let mut removed = root.clone();
    let removal = put(&mut removed, p, "Disenchant", Zone::Hand);
    removed.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    cast(&mut removed, removal, Some(Target::Card(class)));
    finish_resolution(&mut removed);
    removed.state.players[p.index()].mana = [8; 6];
    reject(&mut removed, cast_spell.clone());
    reject(&mut removed, play_land.clone());
    for id in [land, spell] {
        assert!(
            removed
                .observe(p)
                .objects
                .iter()
                .any(|o| o.id == id && o.zone == Zone::Exile)
        );
        assert!(removed.observe(owner).objects.iter().all(|o| o.id != id));
    }

    main_phase(&mut root, owner, Step::Main1);
    let theft = put(&mut root, owner, "Confiscate", Zone::Hand);
    root.state.players[owner.index()].mana = [0, 2, 0, 0, 0, 4];
    cast(&mut root, theft, Some(Target::Card(class)));
    finish_resolution(&mut root);
    assert_eq!(root.object_view(class).controller, owner);
    assert_eq!(root.object_view(class).class_level, Some(3));
    assert!(!root.object_view(a).keywords.contains(Keywords::MENACE));
    root.state.players[owner.index()].mana = [0, 2, 0, 0, 0, 0];
    reject(&mut root, cast_spell.clone());
    reject(&mut root, play_land.clone());
    let public = root.observe(owner);
    assert!(public.objects.iter().all(|o| o.id != spell && o.id != land));
    assert_eq!(root.observe(p).linked_exile.len(), 2);
    let mut outcomes = (false, false);
    for link in public.face_down_exile_links {
        let mut blind = root.clone();
        take(
            &mut blind,
            Action::AttemptHiddenLinkedPlay {
                source,
                marker: link.marker,
            },
        );
        if blind.observe(owner).actions.contains(&play_land) {
            take(&mut blind, play_land.clone());
            assert_eq!(blind.object_view(land).controller, owner);
            assert_eq!(blind.object_view(land).zone, Zone::Battlefield);
            outcomes.0 = true;
        } else {
            take(&mut blind, cast_spell.clone());
            pay(&mut blind);
            finish_resolution(&mut blind);
            assert_eq!(blind.object_view(spell).controller, owner);
            assert_eq!(blind.object_view(spell).zone, Zone::Battlefield);
            assert!(blind.object_view(spell).keywords.contains(Keywords::MENACE));
            assert_eq!(blind.observe(owner).players[owner.index()].mana, [0; 6]);
            outcomes.1 = true;
        }
        assert_eq!(blind.observe(owner).face_down_exile_links.len(), 1);
    }
    assert_eq!(outcomes, (true, true));
}
