use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::OwnersPlaceAttackersInLibraries],
    ),
    ..CardRules::EMPTY
};

fn attack(game: &mut Game, card: CardId, defender: Player) {
    game.state.attackers.push(Attacker {
        card,
        defender: Some(CombatDefender::Player(defender)),
        blocked: false,
    });
}

fn start(game: &mut Game, caster: Player) {
    let spell = put(game, caster, "Opt", Zone::Hand);
    game.state.step = Step::Attackers;
    game.state.priority = caster;
    game.state.pending = Pending::Priority;
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn place(object: ObjectRef, destination: LibraryDestination) -> Action {
    Action::ChooseLibraryDestination {
        object,
        destination,
    }
}

#[test]
fn owners_partition_stolen_attackers_before_private_ordering_and_simultaneous_returns() {
    use LibraryDestination::{Bottom, Top};
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &RETURN)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut game = scenario(p);
        let their = put(&mut game, q, "Hill Giant", Zone::Battlefield);
        game.change_controller(game.object_ref(their), p);
        attack(&mut game, their, q);
        let spare = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let ours = [
            "Grizzly Bears",
            "Air Elemental",
            "Serra Angel",
            "Runeclaw Bear",
        ]
        .map(|n| {
            let id = put(&mut game, p, n, Zone::Battlefield);
            attack(&mut game, id, q);
            game.object_ref(id)
        });
        let stolen = game.object_ref(their);
        let keeper = game.object_ref(spare);
        start(&mut game, q);
        reject(&mut game, place(stolen, Top));
        reject(&mut game, place(keeper, Bottom));
        for (id, side) in ours.into_iter().zip([Top, Bottom, Top, Bottom]) {
            assert_eq!(game.actor(), Some(p));
            assert_eq!(game.observe(p).target_library.unwrap().target, id);
            assert!(game.observe(q).target_library.is_none());
            act(&mut game, place(id, side));
        }
        assert_eq!(game.actor(), Some(q));
        assert_eq!(game.observe(q).last_attacker_placements.len(), 4);
        act(&mut game, place(stolen, Top));
        let public = game.observe(p).last_attacker_placements;
        assert_eq!(public.last(), Some(&(stolen, Top)));
        assert_eq!(game.observe(q).last_attacker_placements, public);
        assert_eq!(game.actor(), Some(p));
        assert!(ours.iter().all(|r| game.on_battlefield(r.card)));
        assert_eq!(game.observe(p).target_library.unwrap().ordering, Some(Top));
        reject(&mut game, place(ours[0], Bottom));
        reject(&mut game, place(ours[1], Top));
        let checkpoint = game.snapshot();
        let mut alternate = game.clone();
        act(&mut alternate, place(ours[0], Top));
        let action = place(ours[2], Top);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), checkpoint);
        assert_eq!(
            game.observe(p).target_library.unwrap().ordering,
            Some(Bottom)
        );
        assert_eq!(
            serde_json::to_value(game.observe(q)).unwrap(),
            serde_json::to_value(alternate.observe(q)).unwrap()
        );
        act(&mut alternate, place(ours[1], Bottom));
        act(&mut game, place(ours[3], Bottom));
        for g in [&mut game, &mut alternate] {
            settle(g);
            assert!(g.on_battlefield(spare));
            assert_eq!(g.observe(p).last_attacker_placements, public);
            assert_eq!(g.observe(q).last_attacker_placements, public);
            assert_eq!(g.top_library_card(q), Some(their));
            assert_eq!(g.public_library_top(q), Some(g.object_ref(their)));
            assert_eq!(g.public_library_top(p), None);
            assert_eq!(g.private_library_top(q, p), None);
            assert!(
                ours.iter()
                    .all(|r| g.object_view(r.card).zone == Zone::Library)
            );
        }
        assert_eq!(
            game.state.players[p.index()].library.first(),
            Some(&ours[1].card)
        );
        assert_eq!(
            game.private_library_top(p, p),
            Some(game.object_ref(ours[2].card))
        );
        assert_eq!(alternate.top_library_card(p), Some(ours[0].card));
        assert_eq!(
            alternate.state.players[p.index()].library.first(),
            Some(&ours[3].card)
        );
        assert_eq!(
            serde_json::to_value(game.observe(q)).unwrap(),
            serde_json::to_value(alternate.observe(q)).unwrap()
        );
    }
}

#[test]
fn prevented_attacker_stays_put_and_bottom_only_keeps_the_known_top() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &RETURN)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let old = game.object_ref(game.top_library_card(p).unwrap());
    game.remember_library_top(p, old);
    for id in [first, second] {
        attack(&mut game, id, p.other());
    }
    start(&mut game, p);
    let first = game.object_ref(first);
    let second = game.object_ref(second);
    act(&mut game, place(first, LibraryDestination::Bottom));
    with_prevented_zone_move(second, || {
        act(&mut game, place(second, LibraryDestination::Top))
    });
    settle(&mut game);
    assert!(game.on_battlefield(second.card));
    assert_eq!(game.public_library_top(p), Some(old));
    assert_eq!(
        game.state.players[p.index()].library.first(),
        Some(&first.card)
    );
}

#[test]
fn opponent_sees_public_attacker_destinations_before_and_after_private_ordering() {
    use LibraryDestination::{Bottom, Top};
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &RETURN)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let [a, b, c] = ["Hill Giant", "Grizzly Bears", "Serra Angel"].map(|name| {
        let id = put(&mut game, p, name, Zone::Battlefield);
        attack(&mut game, id, q);
        game.object_ref(id)
    });
    start(&mut game, q);
    act(&mut game, place(a, Top));
    let mut other = game.clone();
    act(&mut game, place(b, Top));
    act(&mut other, place(b, Bottom));
    let distinguish = |g: &Game, h: &Game| {
        assert!(
            serde_json::to_value(g.observe(q)).unwrap()
                != serde_json::to_value(h.observe(q)).unwrap(),
            "public destinations must distinguish the two worlds"
        );
    };
    distinguish(&game, &other);
    act(&mut game, place(c, Bottom));
    act(&mut other, place(c, Top));
    distinguish(&game, &other);
    act(&mut game, place(a, Top));
    act(&mut other, place(a, Top));
    settle(&mut game);
    settle(&mut other);
    assert_eq!(game.public_library_top(p), None);
    assert_eq!(other.public_library_top(p), None);
    distinguish(&game, &other);
}

#[test]
fn attacker_placements_and_targeted_moves_keep_independent_public_records() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &RETURN)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let first = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let before = g.object_ref(first);
    let spell = put(&mut g, p, "Excommunicate", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(first)));
    settle(&mut g);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    attack(&mut g, attacker, q);
    let source = g.object_ref(attacker);
    start(&mut g, q);
    act(&mut g, place(source, LibraryDestination::Bottom));
    settle(&mut g);
    let checkpoint = g.snapshot();
    let second = put(&mut g, q, "Runeclaw Bear", Zone::Battlefield);
    let next = g.object_ref(second);
    let spell = put(&mut g, p, "Totally Lost", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(second)));
    settle(&mut g);
    for expected in [next, before] {
        for viewer in [p, q] {
            let view = g.observe(viewer);
            assert_eq!(
                view.last_target_library_move.unwrap().target_before,
                expected
            );
            assert_eq!(
                view.last_attacker_placements,
                [(source, LibraryDestination::Bottom)]
            );
        }
        g.restore(&checkpoint).unwrap();
    }
}
