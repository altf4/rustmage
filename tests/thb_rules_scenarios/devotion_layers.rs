//! CR 700.5 and 614.12. A virtual entry and a completed entry see different devotion.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const GREEN: u8 = 16;
const GOD: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: GREEN,
            minimum: 5,
        }],
    }],
    ..CardRules::EMPTY
};
const ALTAR: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::DevotionIncrease(1)],
    }],
    ..CardRules::EMPTY
};
const ENTRY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OtherControlledEntryCountersByManaValue {
                filter: ReplacementFilter::Creature,
                kind: CounterKind::PlusOne,
                maximum: 0,
                at_most: 1,
                above: 1,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

#[test]
fn replacement_omits_the_entrant_then_trigger_and_subtypes_see_its_symbol() {
    let god = named("Fang of Shigeki");
    let watcher = named("Soul-Guide Lantern");
    let _scope = fixture_rules::activate(&[(god, &GOD), (watcher, &ENTRY)]);
    for devotion in [3u64, 4, 5] {
        let mut game = scenario(P);
        spawn(&mut game, P, watcher, Zone::Battlefield);
        let mut symbols = vec![];
        for _ in 0..devotion {
            symbols.push(put(&mut game, P, "Grizzly Bears", Zone::Battlefield));
        }
        let source = spawn(&mut game, P, god, Zone::Hand);
        assert!(game.object_view(source).is_creature());
        cast(&mut game, source, None);
        assert!(game.object_view(source).is_creature());
        branch(&mut game, Action::Pass);
        branch(&mut game, Action::Pass);
        settle(&mut game);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            u64::from(devotion == 5)
        );
        assert_eq!(game.is_creature(source), devotion >= 4);
        assert_eq!(game.has_subtype(source, "Snake"), devotion >= 4);
        assert_eq!(
            game.state.players[P.index()].life,
            20 + i128::from(devotion >= 4)
        );
        assert!(game.keywords(source).contains(Keywords::INDESTRUCTIBLE));
        while symbols.len() > 3 {
            game.move_object(symbols.pop().unwrap(), Zone::Exile);
        }
        assert!(!game.is_creature(source));
        assert!(!game.has_subtype(source, "Snake"));
        assert_eq!(game.object_view(source).kinds, 32);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            u64::from(devotion == 5)
        );
        put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        assert!(game.is_creature(source));
        assert_eq!(
            game.state.players[P.index()].life,
            20 + i128::from(devotion >= 4)
        );
    }
}

const GROWTH: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::Devotion(ChoiceColor::Green),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Stat {
        value: StatValue::Devotion(ChoiceColor::White),
        factor: 1,
    },
};
const CDA: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Cda,
            fragments: &[StaticAbilityFragment::DynamicStats(0, GROWTH)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTION)],
        },
    ],
    extras: &CardExtras {
        dynamic_stats: Some(GROWTH),
        cost_reductions: &[REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn hybrid_symbols_and_altars_count_once_per_union_and_discount_only_generic_mana() {
    let altar = named("Soul-Guide Lantern");
    let cda = named("Colossal Dreadmaw");
    let _scope = fixture_rules::activate(&[(altar, &ALTAR), (cda, &CDA)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, cda, Zone::Hand);
    let land = spawn(&mut game, P, altar, Zone::Battlefield);
    spawn(&mut game, P.other(), altar, Zone::Battlefield);
    put(&mut game, P, "Dryad Militant", Zone::Battlefield);
    let combined = |g: &Game| stat_values::devotion_in_world(g, P, GREEN | 1);
    assert_eq!(combined(&game), 2);
    assert_eq!(game.stats(source).power, 2);
    assert_eq!(
        game.amount_value(
            AmountValue::Devotion(ChoiceColor::White),
            game.object_ref(source),
            P
        ),
        2
    );
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 3];
    reject(&mut game, Action::AnnounceCast { card: source });
    game.state.players[P.index()].mana = [0, 0, 0, 0, 2, 2];
    cast(&mut game, source, None);
    assert_eq!(game.stats(source).power, 2);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(combined(&game), 4);
    assert_eq!(game.stats(source).power, 4);
    game.move_object(land, Zone::Exile);
    assert_eq!(game.stats(source).power, 3);
    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.stats(source).power, 1);
}

#[test]
fn layer_four_survives_ability_loss_and_a_god_leaving_combat_does_not_rejoin_it() {
    const BLANK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
        ),
        ..CardRules::EMPTY
    };
    let god = named("Fang of Shigeki");
    let _scope = fixture_rules::activate(&[(god, &GOD), (Card::Shock, &BLANK)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, god, Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
    }
    assert!(g.is_creature(source));
    let blank = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, blank, Some(Target::Card(source)));
    settle(&mut g);
    assert!(!g.keywords(source).contains(Keywords::INDESTRUCTIBLE));
    let aura = put(&mut g, P, "Ethereal Armor", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(source)));
    settle(&mut g);
    let equipment = put(&mut g, P, "Swiftfoot Boots", Zone::Battlefield);
    g.state.objects[equipment as usize].attached_to = Some(g.object_ref(source));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    branch(&mut g, Action::Attack { card: source });
    branch(&mut g, Action::FinishAttackers);
    assert!(g.state.attackers.iter().any(|a| a.card == source));
    let mut phased = g.clone();
    phased.phase_out_batch(&[bear]);
    assert!(!phased.is_creature(source));
    phased.phase_in_for_untap(P);
    assert!(phased.is_creature(source));
    g.change_controller(g.object_ref(bear), P.other());
    g.state_based_actions();
    assert!(!g.is_creature(source));
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(g.object_view(equipment).attached_to, None);
    assert!(g.state.attackers.is_empty());
    g.change_controller(g.object_ref(bear), P);
    assert!(g.is_creature(source));
    assert!(!g.keywords(source).contains(Keywords::INDESTRUCTIBLE));
    assert!(g.state.attackers.is_empty());
}
