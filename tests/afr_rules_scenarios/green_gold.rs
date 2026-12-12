use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const VOLO: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CreatureTypeUnsharedWithBattlefieldAndGraveyard,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCapturedSpell {
            count: SpellCopyCount::One,
            retarget: false,
        }],
    }],
    ..CardRules::EMPTY
};

const TARRASQUE: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::SourceWasCast,
                keywords: Keywords::HASTE,
            },
            StaticAbilityFragment::SourceConditionalWard {
                condition: StatValue::SourceWasCast,
                ability: 0,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::Ward),
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 10,
            },
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};

const DRIZZT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDiesWithPowerGreaterThanSource,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::DeathPowerAboveSource,
        }],
    }],
    ..CardRules::EMPTY
};

const LAND_ANIMATION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::AnimateTargetsWithAbility {
            spec: AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::HASTE,
                duration: AnimationDuration::Permanent,
            },
            kind: SelfGrantedAbilityKind::ControllerLandStats,
        }],
    ),
    ..CardRules::EMPTY
};

const BEAR_BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(2),
    own_turn: true,
    condition: None,
};
const BEAR_FORM: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceControllerTurnCreatureTypes(&["Bear"]),
            StaticAbilityFragment::BaseStatSetter(0, BEAR_BASE),
        ],
    }],
    extras: &CardExtras {
        base_stat_setter: Some(BEAR_BASE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn count_battlefield(game: &Game, name: &str, player: Player) -> usize {
    let card = Card::from_name(name).unwrap();
    game.state
        .objects
        .iter()
        .filter(|object| {
            object.card == card && object.zone == Zone::Battlefield && object.controller == player
        })
        .count()
}

#[test]
fn creature_cast_compares_both_zones_at_cast_and_copies_even_if_original_is_countered() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &VOLO)]);
    for player in [Player::P0, Player::P1] {
        for (owner, zone, name, qualifies) in [
            (player, Zone::Battlefield, "Grizzly Bears", false),
            (player, Zone::Graveyard, "Grizzly Bears", false),
            (player, Zone::Graveyard, "Three Tree Mascot", false),
            (player.other(), Zone::Battlefield, "Grizzly Bears", true),
            (player.other(), Zone::Graveyard, "Three Tree Mascot", true),
            (player, Zone::Graveyard, "Forest", true),
        ] {
            let mut game = scenario(player);
            put(&mut game, player, "Hill Giant", Zone::Battlefield);
            let existing = put(&mut game, owner, name, zone);
            let original = put(&mut game, player, "Grizzly Bears", Zone::Hand);
            cast(&mut game, original, None);
            assert_eq!(
                game.state.stack.len(),
                1 + usize::from(qualifies),
                "{name} {zone:?} {owner:?}"
            );
            // A changed type pool cannot turn on a missed trigger or turn off a captured one.
            game.move_object(existing, Zone::Exile);
            if qualifies {
                put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
                act(&mut game, Action::Pass);
                let counter = put(&mut game, player.other(), "Cancel", Zone::Hand);
                cast(&mut game, counter, Some(Target::Spell(original)));
            }
            settle(&mut game);
            assert_eq!(
                game.object_view(original).zone,
                if qualifies {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(count_battlefield(&game, "Grizzly Bears", player), 1);
            assert_eq!(game.state.players[player.index()].spells_cast_this_turn, 1);
        }
    }
}

#[test]
fn cast_entry_receipt_follows_control_and_is_absent_from_the_permanent_spell_copy_or_blink() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &VOLO), (Card::GrizzlyBears, &TARRASQUE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let original = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, original, None);
    settle(&mut game);
    let copy = game
        .state
        .objects
        .iter()
        .enumerate()
        .find(|(id, object)| {
            *id as CardId != original
                && object.zone == Zone::Battlefield
                && object.card == Card::GrizzlyBears
        })
        .unwrap()
        .0 as CardId;
    assert!(game.object_view(original).entered_from_cast_spell);
    assert!(
        game.object_view(original)
            .keywords
            .contains(Keywords::HASTE)
    );
    assert!(!game.object_view(copy).entered_from_cast_spell);
    assert!(!game.object_view(copy).keywords.contains(Keywords::HASTE));
    game.change_controller(game.object_ref(original), player.other());
    assert!(
        game.object_view(original)
            .keywords
            .contains(Keywords::HASTE)
    );
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(original)));
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    let checkpoint = game.snapshot();
    reject(&mut game, Action::PayResolutionMana { payment: [1; 6] });
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.object_view(original).damage, 0);
    game.restore(&checkpoint).unwrap();
    let pay_ten = game.legal_actions().into_iter().find(|action|
        matches!(action, Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 10)
    ).unwrap();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| *action == pay_ten)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, pay_ten);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert_eq!(game.object_view(original).damage, 2);
    game.move_object(original, Zone::Exile);
    game.move_object(original, Zone::Battlefield);
    assert!(!game.object_view(original).entered_from_cast_spell);
    assert!(
        !game
            .object_view(original)
            .keywords
            .contains(Keywords::HASTE)
    );
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    game.change_controller(game.object_ref(original), player.other());
    cast(&mut game, shock, Some(Target::Card(original)));
    assert_eq!(game.state.stack.len(), 1);
}

#[test]
fn granted_land_size_counts_its_current_controllers_lands_and_depends_on_retaining_the_ability() {
    let marker = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(marker, &LAND_ANIMATION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let land = put(&mut game, player, "Evolving Wilds", Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
        put(&mut game, player, "Forest", Zone::Battlefield);
        let foreign = put(&mut game, player.other(), "Plains", Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(foreign),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(land).kinds & 3, 3);
        assert!(game.object_view(land).tapped);
        assert!(game.object_view(land).keywords.contains(Keywords::HASTE));
        assert_eq!(game.stats(land), Stats::from(2));
        put(&mut game, player, "Mountain", Zone::Battlefield);
        assert_eq!(game.stats(land), Stats::from(3));
        game.change_controller(game.object_ref(land), player.other());
        assert_eq!(game.stats(land), Stats::from(2));
        // A newer static blank and 1/1 setter removes the grant. Removing it restores the land's own setter.
        let aura = put(&mut game, player, "Witness Protection", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(land)));
        settle(&mut game);
        assert_eq!(game.stats(land), Stats::from(1));
        assert!(!game.object_view(land).keywords.contains(Keywords::HASTE));
        game.move_object(aura, Zone::Graveyard);
        assert_eq!(game.stats(land), Stats::from(2));
        assert!(game.object_view(land).keywords.contains(Keywords::HASTE));
        game.move_object(land, Zone::Exile);
        game.move_object(land, Zone::Battlefield);
        assert!(!game.is_creature(land));
    }
}

#[test]
fn controller_turn_form_replaces_creature_types_and_preserves_counters_and_card_types() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BEAR_FORM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    game.set_counters(source, Counters::of(CounterKind::PlusOne, 1));
    assert!(game.has_subtype(source, "Bear"));
    assert!(!game.has_subtype(source, "Giant"));
    assert_eq!(
        game.stats(source),
        Stats {
            power: 5,
            toughness: 3
        }
    );
    game.change_controller(game.object_ref(source), player.other());
    assert!(!game.has_subtype(source, "Bear"));
    assert!(game.has_subtype(source, "Giant"));
    assert_eq!(
        game.stats(source),
        Stats {
            power: 3,
            toughness: 5
        }
    );
}

#[test]
fn dying_power_is_signed_and_frozen_but_the_source_power_is_rechecked_at_resolution() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRIZZT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let dead = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.objects[source as usize].growth.power = -6;
    game.state.objects[dead as usize].growth.power = -3;
    assert_eq!((game.stats(source).power, game.stats(dead).power), (-3, -1));
    let removal = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(dead)));
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    let checkpoint = game.snapshot();
    game.move_object(dead, Zone::Battlefield);
    game.state.objects[dead as usize].growth.power = 20;
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);
    game.restore(&checkpoint).unwrap();
    game.set_counters(source, Counters::of(CounterKind::PlusOne, 3));
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
    game.restore(&checkpoint).unwrap();
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
}

#[test]
fn a_second_death_trigger_can_grow_the_source_out_of_range_of_the_first() {
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRIZZT)]);
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    for (controller, bonus) in [(player, 3), (player.other(), 4)] {
        let bear = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[bear as usize].growth.power = bonus;
        let removal = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(bear)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
}
