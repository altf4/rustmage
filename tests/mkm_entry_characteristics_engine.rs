//! Characteristic additions after an exact, successful entry.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 3,
        })),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnToBattlefieldThenCounters(&[(CounterKind::Flying, 1)]),
            Instruction::AddEntryResultCharacteristics(CharacteristicAddition {
                card_types: 0,
                creature_types: &["Spirit"],
                colors: 0,
                duration: AnimationDuration::Permanent,
            }),
        ],
    ),
    ..CardRules::EMPTY
};

const TAP_OPPOSING_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentEntryTapped(0, 1),
            StaticAbilityFragment::OpponentNonbasicLandsEnterTapped,
        ],
    }],
    extras: &CardExtras {
        opponent_entry_tapped: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn opposing_creatures_and_nonbasic_lands_enter_tapped_but_ordinary_basics_do_not() {
    let provider = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &TAP_OPPOSING_ENTRY)]);
    let p = Player::P0;
    for entrant in [p, p.other()] {
        let mut game = scenario(entrant);
        spawn(&mut game, p, provider, Zone::Battlefield);
        let basic = put(&mut game, entrant, "Island", Zone::Hand);
        let nonbasic = put(&mut game, entrant, "Botanical Sanctum", Zone::Hand);
        let creature = put(&mut game, entrant, "Grizzly Bears", Zone::Hand);
        let mut nonbasic_branch = game.clone();
        act(&mut game, Action::PlayLand { card: basic });
        assert!(!game.object_view(basic).tapped);
        act(&mut nonbasic_branch, Action::PlayLand { card: nonbasic });
        assert_eq!(nonbasic_branch.object_view(nonbasic).tapped, entrant != p);
        cast(&mut game, creature, None);
        settle(&mut game);
        assert_eq!(game.object_view(creature).tapped, entrant != p);
    }
}

struct ResetPrevention;

impl Drop for ResetPrevention {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
    }
}

#[test]
fn add_a_type_to_the_successful_return_only_for_its_new_incarnation() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &RETURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let returning = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let bystander = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let old = game.object_ref(returning);
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(returning)));
    let mut prevented = game.clone();
    settle(&mut game);
    let entered = game.object_view(returning);
    assert_ne!(entered.reference, old);
    assert_eq!(entered.zone, Zone::Battlefield);
    assert!(entered.has_subtype("Bear"));
    assert!(entered.has_subtype("Spirit"));
    assert!(entered.keywords.contains(Keywords::FLYING));
    assert_eq!(game.counter_count(returning, CounterKind::Flying), 1);
    assert!(!game.object_view(bystander).has_subtype("Spirit"));

    game.move_object(returning, Zone::Exile);
    game.move_object(returning, Zone::Battlefield);
    assert!(!game.object_view(returning).has_subtype("Spirit"));
    assert_eq!(game.counter_count(returning, CounterKind::Flying), 0);

    let _reset = ResetPrevention;
    prevented.state.zone_rules.get_or_insert_default();
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(old)));
    settle(&mut prevented);
    assert_eq!(prevented.object_ref(returning), old);
    assert_eq!(prevented.object_view(returning).zone, Zone::Graveyard);
    assert!(!prevented.object_view(returning).has_subtype("Spirit"));
    assert!(!prevented.object_view(bystander).has_subtype("Spirit"));
}

#[test]
fn source_keeps_entry_turn_hexproof_after_a_change_of_controller() {
    const ENTRY_TURN_HEXPROOF: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::SourceEnteredThisTurn,
                keywords: Keywords::HEXPROOF,
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ENTRY_TURN_HEXPROOF)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let prior = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..2 {
        game.state.step = Step::End;
        game.give_priority();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
    }
    game.state.step = Step::Main1;
    game.give_priority();
    assert_eq!(game.state.active, player);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    let source = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    assert!(!game.keywords(prior).contains(Keywords::HEXPROOF));
    cast(&mut game, source, None);
    settle(&mut game);
    assert!(game.keywords(source).contains(Keywords::HEXPROOF));

    let object = game.object_ref(source);
    game.record_control(object, opponent, None);
    assert_eq!(game.object_view(source).controller, opponent);
    assert_eq!(game.object_ref(source), object);
    assert!(game.keywords(source).contains(Keywords::HEXPROOF));
    let mut attempted = game.clone();
    let removal = put(&mut attempted, player, "Shock", Zone::Hand);
    act(&mut attempted, Action::AnnounceCast { card: removal });
    reject(
        &mut attempted,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );

    game.state.step = Step::End;
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.active, opponent);
    assert_eq!(game.object_ref(source), object);
    assert!(!game.keywords(source).contains(Keywords::HEXPROOF));
}
