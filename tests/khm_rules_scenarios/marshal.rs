use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OTHER: SacrificeFilter = SacrificeFilter {
    kinds: 1,
    keywords: Keywords::NONE,
    source_only: false,
    nonland: false,
    other: true,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const MARSHAL: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::MoveOwnedGraveyardCard {
                        kinds: 1,
                        to_bottom: false,
                    },
                    players: PlayerSet::Controller,
                    filter: OTHER,
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::ReflexiveForChosenGraveyardExile { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersOnOtherCreaturesSharingExiledType {
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
const SHIFTER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CHANGELING,
    ..CardRules::EMPTY
};
const TAKE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GainControlUntilEndTurn],
    ),
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};
const RESTORE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::ReturnToBattlefield],
    ),
    ..CardRules::EMPTY
};
const MOVE_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::MoveFaceUpExileToGraveyard { owner: Player::P0 },
            players: PlayerSet::Controller,
            filter: OTHER,
            amount: 1,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
const NO_EXILE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};

fn resolve_one(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn priority(game: &mut Game, player: Player) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(player));
}
fn enter(game: &mut Game, player: Player) -> CardId {
    let card = put(game, player, "Serra Angel", Zone::Hand);
    cast(game, card, None);
    resolve_one(game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert_eq!(game.state.stack.len(), 1);
    resolve_one(game);
    card
}
fn pick(game: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(id),
    }
}
fn choose_object(game: &mut Game, id: CardId) {
    let action = pick(game, id);
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}
fn count(game: &Game, id: CardId) -> u64 {
    game.counter_count(id, CounterKind::PlusOne)
}

#[test]
fn entering_can_decline_or_exile_one_card_and_the_counterable_reflexive_uses_current_control() {
    let angel = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (angel, &MARSHAL),
        (Card::from_name("Bear Cub").unwrap(), &SHIFTER),
        (Card::from_name("Opt").unwrap(), &TAKE),
        (Card::from_name("Negate").unwrap(), &COUNTER),
    ]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let match_card = put(&mut game, p, "Angelic Quartermaster", Zone::Graveyard);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    let foreign = put(&mut game, q, "Angelic Quartermaster", Zone::Graveyard);
    let other_angel = spawn(&mut game, p, angel, Zone::Battlefield);
    let shifter = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let opposing = spawn(&mut game, q, angel, Zone::Battlefield);
    let source = enter(&mut game, p);
    assert_eq!(game.state.pending, Pending::EffectChoice { player: p });
    for wrong in [foreign, land] {
        let action = pick(&game, wrong);
        reject(&mut game, action);
    }
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert!(declined.state.stack.is_empty());
    assert_eq!(declined.object_view(match_card).zone, Zone::Graveyard);

    choose_object(&mut game, match_card);
    assert_eq!(game.object_view(match_card).zone, Zone::Exile);
    let trigger = &game.state.stack[0];
    assert_eq!(
        trigger.reflexive_subject.as_ref().unwrap().object,
        game.object_ref(match_card)
    );
    assert_eq!(trigger.source.unwrap().object, game.object_ref(source));
    let stack = trigger.id;
    assert_eq!(count(&game, other_angel), 0);
    let mut countered = game.clone();
    priority(&mut countered, q);
    let negate = put(&mut countered, q, "Negate", Zone::Hand);
    cast(&mut countered, negate, Some(Target::Stack(stack)));
    settle(&mut countered);
    assert_eq!(count(&countered, shifter), 0);
    assert_eq!(countered.object_view(match_card).zone, Zone::Exile);
    let mut stolen = game.clone();
    priority(&mut stolen, q);
    let take = put(&mut stolen, q, "Opt", Zone::Hand);
    cast(&mut stolen, take, Some(Target::Card(other_angel)));
    settle(&mut stolen);
    assert_eq!(stolen.object_view(other_angel).controller, q);
    assert_eq!(count(&stolen, other_angel), 0);
    assert_eq!(count(&stolen, shifter), 1);
    settle(&mut game);
    for id in [source, unrelated, opposing] {
        assert_eq!(count(&game, id), 0);
    }
    for id in [other_angel, shifter] {
        assert_eq!(count(&game, id), 1);
    }
}

#[test]
fn the_death_choice_excludes_its_own_graveyard_arrival_and_a_returned_marshal_is_another_recipient()
{
    let angel = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (angel, &MARSHAL),
        (Card::from_name("Opt").unwrap(), &RESTORE),
        (Card::from_name("Short Bow").unwrap(), &NO_EXILE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, angel, Zone::Battlefield);
    let other = spawn(&mut game, p, angel, Zone::Graveyard);
    let original = game.object_ref(source);
    let murder = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(source)));
    resolve_one(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    let mut prohibited = game.clone();
    put(&mut prohibited, p.other(), "Short Bow", Zone::Battlefield);
    resolve_one(&mut prohibited);
    assert!(prohibited.state.stack.is_empty());
    assert_eq!(prohibited.object_view(other).zone, Zone::Graveyard);
    resolve_one(&mut game);
    let wrong = pick(&game, source);
    reject(&mut game, wrong);
    choose_object(&mut game, other);
    assert_eq!(game.state.stack[0].source.unwrap().object, original);
    let returning = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, returning, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(source), original);
    assert_eq!(count(&game, source), 1);
}

#[test]
fn shared_types_use_the_exact_exiled_cards_current_or_last_known_characteristics() {
    let angel = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[
        (angel, &MARSHAL),
        (Card::from_name("Opt").unwrap(), &MOVE_EXILE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let leyline = put(&mut game, p, "Leyline of Transformation", Zone::Hand);
    cast(&mut game, leyline, None);
    resolve_one(&mut game);
    let bear_type = CreatureType::from_name("Bear").unwrap();
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(bear_type),
        },
    );
    settle(&mut game);
    let grave = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    enter(&mut game, p);
    choose_object(&mut game, grave);
    let exiled = game.object_ref(grave);
    for move_first in [true, false] {
        let mut branch = game.clone();
        for move_card in [move_first, !move_first] {
            if move_card {
                let instant = put(&mut branch, p, "Opt", Zone::Hand);
                cast(&mut branch, instant, None);
                resolve_one(&mut branch);
                choose_object(&mut branch, grave);
                assert_eq!(branch.object_view(grave).zone, Zone::Graveyard);
            } else {
                let destroy = put(&mut branch, p, "Disenchant", Zone::Hand);
                cast(&mut branch, destroy, Some(Target::Card(leyline)));
                resolve_one(&mut branch);
            }
        }
        let event = branch.state.stack[0].event_object.as_ref().unwrap();
        assert_eq!(event.object, exiled);
        assert_eq!(event.subtype_lki.unwrap().has_subtype("Bear"), move_first);
        settle(&mut branch);
        assert_eq!(count(&branch, bear), u64::from(move_first));
        assert_eq!(count(&branch, giant), 1);
    }
    let destroy = put(&mut game, p, "Disenchant", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(leyline)));
    settle(&mut game);
    assert_eq!(game.object_view(grave).zone, Zone::Exile);
    assert_eq!(count(&game, bear), 0);
    assert_eq!(count(&game, giant), 1);
}
