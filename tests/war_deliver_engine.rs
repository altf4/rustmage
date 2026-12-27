//! Announced graveyard bindings remain exact through the opponent's choice.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const DELIVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 4,
        }),
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: PLANESWALKER_KIND,
                    exclude: 0,
                    subtype: Some("Chandra"),
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
                minimum: 1,
                skip: 2,
            },
            Instruction::ReturnAllTargetsToHand,
            Instruction::Skip(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUnchosenGraveyardTargetsToHand { group: 0 },
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 2,
                optional_skip: None,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_return(game: &mut Game, targets: &[CardId]) -> CardId {
    let spell = put(game, P, "Shock", Zone::Hand);
    let targets: Vec<_> = targets.iter().copied().map(Target::Card).collect();
    announce(game, spell, &targets);
    spell
}

#[test]
fn the_opponent_keeps_two_exact_surviving_targets_and_sees_only_the_announced_cohort() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DELIVER)]);
    let mut game = scenario(P);
    let [first, second, returned, stale] = ["Bear Cub", "Hill Giant", "Forest", "Grizzly Bears"]
        .map(|name| put(&mut game, P, name, Zone::Graveyard));
    let not_targeted = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Forest", Zone::Graveyard);
    let spell = announce_return(&mut game, &[first, second, returned, stale]);
    let stale_before = game.object_ref(stale);
    game.move_object(stale, Zone::Exile);
    game.move_object(stale, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let [first, second, returned] = [first, second, returned].map(|id| game.object_ref(id));
    for viewer in [P, Q] {
        let view = game.observe(viewer).effect_choice.unwrap();
        assert_eq!(view.candidates, [first, second, returned]);
        assert_eq!(view.required, [0, 2]);
        assert!(!view.optional);
    }
    for object in [
        stale_before,
        game.object_ref(stale),
        game.object_ref(not_targeted),
        game.object_ref(foreign),
    ] {
        reject(&mut game, Action::ChooseEffectObject { object });
    }
    reject(&mut game, Action::ChooseOptional { accept: false });
    act(&mut game, Action::ChooseEffectObject { object: first });
    reject(&mut game, Action::ChooseEffectObject { object: first });
    assert_eq!(game.object_view(returned.card).zone, Zone::Graveyard);
    let next = Action::ChooseEffectObject { object: second };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == next)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(Q, indexed.revision(), index).unwrap();
    act(&mut game, next.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, next);
    assert_eq!(game.snapshot(), indexed.snapshot());

    for id in [first.card, second.card, stale, not_targeted, foreign] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(returned.card).zone, Zone::Hand);
    assert!(
        game.observe(Q)
            .known_hand
            .contains(&game.object_ref(returned.card))
    );
}

#[test]
fn the_live_controlled_planeswalker_branch_skips_the_choice_and_returns_every_target() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DELIVER)]);
    for controller in [P, Q] {
        let mut game = scenario(P);
        let walker = put(
            &mut game,
            controller,
            "Chandra, Awakened Inferno",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 3);
        let cards = ["Bear Cub", "Hill Giant"].map(|name| put(&mut game, P, name, Zone::Graveyard));
        let spell = announce_return(&mut game, &cards);
        pass_pair(&mut game);
        if controller == Q {
            assert_eq!(game.actor(), Some(Q));
            for id in cards {
                let object = game.object_ref(id);
                act(&mut game, Action::ChooseEffectObject { object });
            }
        }
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        assert!(game.observe(controller).effect_choice.is_none());
        for id in cards {
            assert_eq!(
                game.object_view(id).zone,
                if controller == P {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

#[test]
fn no_announced_targets_still_exiles_the_spell_but_all_illegal_targets_do_not() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DELIVER)]);
    for announce_target in [false, true] {
        let mut game = scenario(P);
        let card = put(&mut game, P, "Bear Cub", Zone::Graveyard);
        let targets = if announce_target { vec![card] } else { vec![] };
        let spell = announce_return(&mut game, &targets);
        if announce_target {
            game.move_object(card, Zone::Exile);
        }
        pass_pair(&mut game);
        assert!(game.state.stack.is_empty());
        assert_eq!(
            game.object_view(spell).zone,
            if announce_target {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
    }
}
