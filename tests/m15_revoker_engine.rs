//! Named prohibitions apply to the actual source of an activation in any zone.
use crate::support::*;
use rustmage::{AutoTapOptions, AutoTapStatus};
use rustmage_core::engine::temporary_copy::CopyDeadline;
use rustmage_core::{CardName, cards::authored::*, cards::*, engine::*};

const LOCK: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandCardName),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NamedActivationsProhibited],
    }],
    ..CardRules::EMPTY
};

fn name(name: &str) -> EntryChoiceValue {
    EntryChoiceValue::CardName(CardName::from_name(name).unwrap())
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn lock(game: &mut Game, player: Player, chosen: &str) -> CardId {
    let provider = spawn(game, player, Card::GrizzlyBears, Zone::Battlefield);
    game.set_entry_value(game.object_ref(provider), name(chosen));
    provider
}

#[test]
fn choosing_a_nonland_is_public_and_blocks_intrinsic_mana_but_not_casting() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LOCK)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let provider = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let chosen = "Llanowar Elves";
    let own = put(&mut game, p, chosen, Zone::Battlefield);
    let other = put(&mut game, p.other(), chosen, Zone::Battlefield);
    let spell = put(&mut game, p, chosen, Zone::Hand);
    put(&mut game, p.other(), "Shock", Zone::Hand);
    cast(&mut game, provider, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let choose = |card| Action::ChooseEntryValue { value: name(card) };
    for viewer in [p, p.other()] {
        assert!(
            game.observe(viewer)
                .entry_value
                .unwrap()
                .opponent_hand
                .is_none()
        );
    }
    reject(&mut game, choose("Forest"));
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choose(chosen))
        .unwrap();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    drop(game);
    act(&mut raw, choose(chosen));
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.object_view(provider).entry_choice, Some(name(chosen)));
    reject(&mut raw, Action::TapMana { card: own });
    let mut opponent = raw.clone();
    act(&mut opponent, Action::Pass);
    reject(&mut opponent, Action::TapMana { card: other });
    indexed.restore(&before).unwrap();
    act(&mut indexed, choose("Mind Stone"));
    act(&mut indexed, Action::TapMana { card: own });
    raw.state.players[p.index()].mana = [0; 6];
    let cast = Action::AnnounceCast { card: spell };
    reject(&mut raw, cast.clone());
    let forest = put(&mut raw, p, "Forest", Zone::Battlefield);
    act(&mut raw, cast);
    reject(&mut raw, Action::TapMana { card: own });
    let id = raw.observe(p).attempt.unwrap().attempt_id;
    let revision = raw.revision();
    let result = raw
        .auto_pay_mana(p, revision, id, &AutoTapOptions::default())
        .unwrap();
    assert_eq!(result.status, AutoTapStatus::Completed, "{result:?}");
    assert!(!raw.object_view(own).tapped);
    assert!(raw.object_view(forest).tapped);
    assert_eq!(raw.object_view(spell).zone, Zone::Stack);
}

#[test]
fn a_mana_inclusive_lock_stacks_with_nonmana_locks_and_ends_on_ability_loss() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LOCK)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let stone = put(&mut game, p, "Mind Stone", Zone::Battlefield);
    let mana = Action::ActivateMana {
        card: stone,
        ability: 0,
        payment: [0; 6],
        production: [0, 0, 0, 0, 0, 1],
        counter_payment: Counters::default(),
    };
    let draw = activation(stone, 1);
    assert!(game.legal_actions().contains(&draw));
    let needle = put(&mut game, p.other(), "Pithing Needle", Zone::Battlefield);
    game.set_entry_value(game.object_ref(needle), name("Mind Stone"));
    reject(&mut game, draw.clone());
    act(&mut game.clone(), mana.clone());
    let first = lock(&mut game, p, "Mind Stone");
    let second = lock(&mut game, p.other(), "Mind Stone");
    reject(&mut game, mana.clone());
    game.move_object(first, Zone::Exile);
    reject(&mut game, mana.clone());
    game.remove_abilities_exact(
        &[game.object_ref(second)],
        game.object_ref(needle),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    act(&mut game.clone(), mana);
    reject(&mut game, draw.clone());
    game.move_object(needle, Zone::Graveyard);
    act(&mut game, draw);
}

#[test]
fn granted_mana_uses_the_recipients_current_name_and_the_lock_uses_its_entry_origin() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LOCK)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let grant = put(&mut game, p, "Cryptolith Rite", Zone::Battlefield);
    let elf = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let cub = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let grantor = game.object_ref(grant);
    let mana = |card| Action::TapGrantedMana {
        card,
        grantor,
        production: [0, 1, 0, 0, 0, 0],
    };
    lock(&mut game, p, "Cryptolith Rite");
    act(&mut game.clone(), mana(elf));
    let source = lock(&mut game, p.other(), "Llanowar Elves");
    reject(&mut game, mana(elf));
    act(&mut game.clone(), mana(cub));
    game.apply_temporary_copy(
        game.object_ref(cub),
        CopyRecipe::new(Card::LlanowarElves),
        CopyDeadline::EndOfTurn,
    );
    reject(&mut game, mana(cub));
    game.apply_temporary_copy(
        game.object_ref(source),
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    act(&mut game.clone(), mana(elf));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    game.state.pending = Pending::Priority;
    game.state.priority = p;
    reject(&mut game, mana(elf));
    act(&mut game, mana(cub));
}

#[test]
fn naming_closes_hand_graveyard_and_exile_routes_but_leaves_the_stack_alone() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LOCK)]);
    let p = Player::P1;
    for (card, zone) in [
        ("Cast Out", Zone::Hand),
        ("Aven Wind Guide", Zone::Graveyard),
        ("Torrent Elemental", Zone::Exile),
    ] {
        let mut game = scenario(p);
        let id = put(&mut game, p, card, zone);
        let action = activation(id, 0);
        assert!(game.legal_actions().contains(&action), "{card}");
        let source = lock(&mut game, p.other(), card);
        reject(&mut game, action.clone());
        game.move_object(source, Zone::Graveyard);
        act(&mut game, action);
        if zone == Zone::Hand {
            pay(&mut game);
            assert_eq!(game.object_view(id).zone, Zone::Graveyard);
            assert_eq!(game.state.stack.len(), 1);
            lock(&mut game, p, card);
            settle(&mut game);
            assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
        }
    }
}

#[test]
fn activation_name_indexes_are_shared_across_an_immutable_menu() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LOCK)]);
    let p = Player::P0;
    for (sources, width) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut game = scenario(p);
        for _ in 0..sources {
            lock(&mut game, p.other(), "Llanowar Elves");
        }
        let targets: Vec<_> = (0..width)
            .map(|_| spawn(&mut game, p, Card::LlanowarElves, Zone::Battlefield))
            .collect();
        Game::limit_next_legality_check(20 * game.state.objects.len());
        game.check_work(|| {
            ability_evaluation::during_visit(&game, || {
                for id in targets {
                    assert!(game.activation_prohibited(p, id));
                    assert!(game.named_activation_prohibited(id));
                }
            });
        })
        .expect("entry choices must be indexed once, not rescanned per ability");
    }
}
