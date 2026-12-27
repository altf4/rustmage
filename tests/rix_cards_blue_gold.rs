//! Actual Rivals blue spells, Ascend, Raid and canonical reprints.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;
pub(super) const O: Player = Player::P1;

pub(super) fn reach(game: &mut Game, mut ready: impl FnMut(&Game) -> bool) {
    for _ in 0..36 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("never reached the expected played decision");
}

pub(super) fn target(game: &mut Game, target: Target) {
    let action = Action::ChooseTarget { target };
    reach(game, |game| game.legal_actions().contains(&action));
    act(game, action);
}

pub(super) fn declare(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

pub(super) fn step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

pub(super) fn next_spell(game: &Game) -> Target {
    Target::Spell(game.state.stack.last().unwrap().source.unwrap().id)
}

fn drawn(game: &Game, player: Player) -> usize {
    game.observe(player).players[player.index()].hand_count
}

#[test]
fn crashing_tide_bounces_off_turn_and_flood_retrieves_an_exact_spell() {
    let mut game = scenario(O);
    let host = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let tide = put(&mut game, P, "Crashing Tide", Zone::Hand);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(P));
    reject(&mut game, Action::AnnounceCast { card: tide });
    put(&mut game, P, "Mist-Cloaked Herald", Zone::Battlefield);
    let own = drawn(&game, P);
    let library = game.observe(P).players[P.index()].library_count;
    cast(&mut game, tide, Some(Target::Card(host)));
    settle(&mut game);
    assert_eq!(game.object_view(host).zone, Zone::Hand);
    assert_eq!(drawn(&game, P), own);
    assert_eq!(
        game.observe(P).players[P.index()].library_count + 1,
        library
    );

    let mut game = scenario(P);
    let opt = put(&mut game, P, "Opt", Zone::Graveyard);
    let foreign = put(&mut game, O, "Opt", Zone::Graveyard);
    let flood = put(&mut game, P, "Flood of Recollection", Zone::Hand);
    assert!(!game.legal_actions().iter().any(|a| matches!(a,
        Action::Cast { card, target: Some(Target::Card(id)), .. } if *card == flood && *id == foreign)));
    cast(&mut game, flood, Some(Target::Card(opt)));
    let mut stale = game.clone();
    stale.move_object(opt, Zone::Exile);
    stale.move_object(opt, Zone::Graveyard);
    settle(&mut stale);
    settle(&mut game);
    assert_eq!(stale.object_view(flood).zone, Zone::Graveyard);
    assert_eq!(stale.object_view(opt).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opt).zone, Zone::Hand);
    assert_eq!(game.object_view(flood).zone, Zone::Exile);
}

#[test]
fn ascend_spells_resolve_the_actual_choice_or_card_count() {
    for count in [9, 10] {
        let mut game = scenario(P);
        for _ in 0..count {
            put(&mut game, P, "Island", Zone::Battlefield);
        }
        let secrets = put(&mut game, P, "Secrets of the Golden City", Zone::Hand);
        cast(&mut game, secrets, None);
        assert!(!game.observe(P).players[P.index()].citys_blessing);
        settle(&mut game);
        assert_eq!(
            game.observe(O).players[P.index()].citys_blessing,
            count == 10
        );
        assert_eq!(drawn(&game, P), if count == 10 { 3 } else { 2 });
    }

    let mut game = scenario(P);
    for _ in 0..10 {
        put(&mut game, P, "Island", Zone::Battlefield);
    }
    let host = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let expel = put(&mut game, P, "Expel from Orazca", Zone::Hand);
    cast(&mut game, expel, Some(Target::Card(host)));
    let yes = Action::ChooseOptional { accept: true };
    reach(&mut game, |game| game.legal_actions().contains(&yes));
    let mut no = game.clone();
    act(&mut no, Action::ChooseOptional { accept: false });
    settle(&mut no);
    assert_eq!(no.object_view(host).zone, Zone::Hand);
    act(&mut game, yes);
    settle(&mut game);
    assert_eq!(game.state.players[O.index()].library.last(), Some(&host));
    assert!(game.observe(O).players[P.index()].citys_blessing);
}

#[test]
fn ascend_permanents_update_immediately_and_blessing_survives_departure() {
    let mut game = scenario(P);
    let spire = put(&mut game, P, "Spire Winder", Zone::Battlefield);
    let scoundrel = put(&mut game, P, "Slippery Scoundrel", Zone::Battlefield);
    let awakening = put(&mut game, P, "Kumena's Awakening", Zone::Battlefield);
    for _ in 0..6 {
        put(&mut game, P, "Island", Zone::Battlefield);
    }
    step(&mut game, Step::Upkeep);
    settle(&mut game);
    assert_eq!((drawn(&game, P), drawn(&game, O)), (1, 1));
    assert_eq!(stats(&game, spire), (2, 3));
    assert!(
        !game
            .object_view(scoundrel)
            .keywords
            .intersects(Keywords::HEXPROOF.union(Keywords::CANT_BE_BLOCKED))
    );
    game.state.step = Step::Main1;
    game.state.players[P.index()].mana = [8; 6];
    let guardian = put(&mut game, P, "Sworn Guardian", Zone::Hand);
    cast(&mut game, guardian, None);
    settle(&mut game);
    assert!(game.observe(O).players[P.index()].citys_blessing);
    assert_eq!(stats(&game, spire), (3, 4));
    assert!(
        game.object_view(scoundrel)
            .keywords
            .contains(Keywords::HEXPROOF.union(Keywords::CANT_BE_BLOCKED))
    );
    game.move_object(guardian, Zone::Graveyard);
    game.move_object(spire, Zone::Graveyard);
    step(&mut game, Step::Upkeep);
    settle(&mut game);
    assert_eq!((drawn(&game, P), drawn(&game, O)), (2, 1));
    assert_eq!(game.object_view(awakening).zone, Zone::Battlefield);
    assert!(game.observe(O).players[P.index()].citys_blessing);
}

#[test]
fn raid_spells_use_the_declared_attack_and_real_payments() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let siren = put(&mut game, P, "Siren Reaver", Zone::Hand);
    game.state.players[P.index()].mana = [0, 3, 0, 0, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: siren });
    declare(&mut game, &[attacker]);
    game.move_object(attacker, Zone::Graveyard);
    game.state.step = Step::Main2;
    game.give_priority();
    game.state.players[P.index()].mana = [0, 3, 0, 0, 0, 0];
    cast(&mut game, siren, None);
    let paid = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(paid.mana_spent(), 3);
    settle(&mut game);
    assert_eq!(stats(&game, siren), (3, 2));

    let host = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let rig = put(&mut game, P, "Deadeye Rig-Hauler", Zone::Hand);
    game.state.players[P.index()].mana = [0, 8, 0, 0, 0, 0];
    cast(&mut game, rig, None);
    target(&mut game, Target::Card(host));
    let yes = Action::ChooseOptional { accept: true };
    reach(&mut game, |game| game.legal_actions().contains(&yes));
    act(&mut game, yes);
    settle(&mut game);
    assert_eq!(game.object_view(host).zone, Zone::Hand);

    let counter = put(&mut game, P, "Admiral's Order", Zone::Hand);
    let bait = put(&mut game, O, "Opt", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, bait, None);
    let spell = next_spell(&game);
    act(&mut game, Action::Pass);
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card: counter });
    choose(&mut game, |action| {
        matches!(action, Action::ChooseSpellCost { .. })
    });
    act(&mut game, Action::ChooseTarget { target: spell });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().mana_spent(),
        1
    );
    settle(&mut game);
    assert_eq!(game.object_view(bait).zone, Zone::Graveyard);
    assert_eq!(drawn(&game, O), 1);
}

#[test]
fn hornswoggle_produces_treasure_even_on_an_uncounterable_creature() {
    let mut game = scenario(O);
    let target_card = put(&mut game, O, "Tyrranax Rex", Zone::Hand);
    let horn = put(&mut game, P, "Hornswoggle", Zone::Hand);
    cast(&mut game, target_card, None);
    let spell = next_spell(&game);
    act(&mut game, Action::Pass);
    cast(&mut game, horn, Some(spell));
    settle(&mut game);
    assert_eq!(game.object_view(target_card).zone, Zone::Battlefield);

    let mut game2 = scenario(P);
    let sailor = put(&mut game2, P, "Sailor of Means", Zone::Hand);
    cast(&mut game2, sailor, None);
    settle(&mut game2);
    for game in [&mut game, &mut game2] {
        let treasure = game
            .observe(P)
            .objects
            .into_iter()
            .find(|o| o.zone == Zone::Battlefield && o.has_subtype("Treasure"))
            .unwrap();
        assert_eq!(treasure.controller, P);
        if game.actor() != Some(P) {
            act(game, Action::Pass);
        }
        let old = game.observe(P).players[P.index()].mana[3];
        choose(
            game,
            |a| matches!(a, Action::ActivateMana { card, production, .. } if *card == treasure.id && production[3] == 1),
        );
        assert_eq!(game.observe(P).players[P.index()].mana[3], old + 1);
        assert_ne!(game.object_view(treasure.id).zone, Zone::Battlefield);
    }
    assert_eq!(stats(&game2, sailor), (1, 4));
}

#[test]
fn augur_and_silvergill_make_real_private_choices() {
    let mut game = scenario(P);
    let a = put(&mut game, P, "Island", Zone::Hand);
    let b = put(&mut game, P, "Cancel", Zone::Hand);
    let augur = put(&mut game, P, "Riverwise Augur", Zone::Hand);
    cast(&mut game, augur, None);
    let first = Action::Sacrifice {
        object: game.object_ref(a),
    };
    reach(&mut game, |game| game.legal_actions().contains(&first));
    assert!(game.observe(O).effect_choice.is_none());
    act(&mut game, first);
    let second = game.object_ref(b);
    act(&mut game, Action::Sacrifice { object: second });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].library.last(), Some(&b));
    assert_eq!(
        game.state.players[P.index()].library.iter().rev().nth(1),
        Some(&a)
    );

    let mut game = scenario(P);
    let silver = put(&mut game, P, "Silvergill Adept", Zone::Hand);
    let merfolk = put(&mut game, P, "Mist-Cloaked Herald", Zone::Hand);
    let nonmerfolk = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    game.state.players[P.index()].mana = [0, 2, 0, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card: silver });
    for _ in 0..6 {
        if game.state.announcing.is_none() {
            break;
        }
        if matches!(game.state.pending, Pending::BeholdCost { .. }) {
            assert!(game.observe(O).behold_cost.is_none());
            let wrong = game.object_ref(nonmerfolk);
            reject(&mut game, Action::ChooseBeholdCost { object: wrong });
        }
        choose(&mut game, |a| {
            matches!(a, Action::ChooseBeholdCost { object } if object.card == merfolk)
                || matches!(
                    a,
                    Action::ChooseSpellCost { .. }
                        | Action::ChooseCastBehold { pay: true }
                        | Action::ChooseCastCost { .. }
                        | Action::PayCosts { .. }
                )
        });
    }
    assert!(
        game.observe(O)
            .known_hand
            .contains(&game.object_ref(merfolk))
    );
    settle(&mut game);
    assert_eq!(stats(&game, silver), (2, 1));
    assert_eq!(drawn(&game, P), 3);
}

#[test]
fn darter_and_canonical_merfolk_change_actual_blocking_legality() {
    let mut game = scenario(P);
    let darter = put(&mut game, P, "River Darter", Zone::Battlefield);
    let herald = put(&mut game, P, "Mist-Cloaked Herald", Zone::Battlefield);
    let corsair = put(&mut game, P, "Kitesail Corsair", Zone::Battlefield);
    let ordinary = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let dinosaur = put(&mut game, O, "Colossal Dreadmaw", Zone::Battlefield);
    assert!(
        !game
            .object_view(corsair)
            .keywords
            .contains(Keywords::FLYING)
    );
    declare(&mut game, &[darter, herald, corsair]);
    reach(&mut game, |game| {
        matches!(game.state.pending, Pending::Blockers)
    });
    assert!(
        game.object_view(corsair)
            .keywords
            .contains(Keywords::FLYING)
    );
    for (blocker, attacker) in [(dinosaur, darter), (ordinary, herald), (ordinary, corsair)] {
        reject(&mut game, Action::Block { blocker, attacker });
    }
    act(
        &mut game,
        Action::Block {
            blocker: ordinary,
            attacker: darter,
        },
    );

    let mut game = scenario(P);
    let soul = put(&mut game, P, "Soul of the Rapids", Zone::Hand);
    cast(&mut game, soul, None);
    settle(&mut game);
    assert_eq!(stats(&game, soul), (3, 2));
    assert!(
        game.object_view(soul)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::HEXPROOF))
    );
    let guardian = put(&mut game, P, "Sworn Guardian", Zone::Hand);
    cast(&mut game, guardian, None);
    settle(&mut game);
    assert_eq!(stats(&game, guardian), (1, 3));
}
