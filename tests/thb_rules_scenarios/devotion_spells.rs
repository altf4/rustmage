//! Spell restrictions use the chosen face and stack mana value. Damage and sizes are sampled on resolution.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
const DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::ManaValueMinimum {
        filter: &CastFilter::Any,
        minimum: 5,
    },
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const STORM: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CostReduction(DISCOUNT),
            StaticAbilityFragment::SpellsCastByControllerUncounterableAtLeast(5),
        ],
    }],
    ..CardRules::EMPTY
};
const STORM_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Multiple {
                    value: &AmountValue::ChosenX,
                    factor: 2,
                },
                players: GroupDamagePlayers::None,
                target_amount: 0,
            },
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn declared_x_unlocks_discount_and_protection_until_the_provider_leaves() {
    let card = named("Exsanguinate");
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &STORM), (card, &STORM_DAMAGE)]);
    for x in [0, 2, 3] {
        let mut g = scenario(P);
        let provider = spawn(&mut g, P, Card::HillGiant, Zone::Battlefield);
        let spell = spawn(&mut g, P, card, Zone::Hand);
        g.state.players[P.index()].mana = [0, 0, 2, 0, 0, 2];
        branch(&mut g, Action::AnnounceCast { card: spell });
        reject(&mut g, Action::ChooseX { value: 4 });
        branch(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        let id = g.state.stack.last().unwrap().id;
        assert_eq!(
            g.state.players[P.index()].mana[5],
            if x == 0 { 2 } else { 0 }
        );
        let mut other = g.clone();
        assert_eq!(other.counter_stack_item(id, false), x < 3);
        // "Spells you cast" follows the caster even if control changes.
        let mut stolen = g.clone();
        stolen.change_controller(g.object_ref(spell), P.other());
        assert_eq!(stolen.counter_stack_item(id, false), x < 3);
        let original = g.state.stack.last().unwrap().clone();
        let copy = g.allocate_spell_copy(&original, P);
        let copy_id = copy.id;
        g.state.stack.push(copy);
        assert!(
            g.counter_stack_item(copy_id, false),
            "a spell copy wasn't cast"
        );
        g.move_object(provider, Zone::Exile);
        assert!(g.counter_stack_item(id, false));
    }
}
#[test]
fn doubled_x_hits_flyers_on_both_sides_including_late_gains() {
    let card = named("Exsanguinate");
    let _scope = fixture_rules::activate(&[(card, &STORM_DAMAGE)]);
    let mut g = scenario(P);
    let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, P.other(), "Serra Angel", Zone::Battlefield);
    let ground = put(&mut g, P.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut g, P, card, Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    branch(&mut g, Action::ChooseX { value: 1 });
    pay(&mut g);
    g.grant_keyword_effects(&[own], g.object_ref(own), Keywords::FLYING);
    settle(&mut g);
    assert_eq!(g.object_view(own).damage, 2);
    assert_eq!(g.object_view(enemy).damage, 2);
    assert_eq!(g.object_view(ground).damage, 0);
}

const SPINNER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledSpellsUncounterable(1 | 32)],
    }],
    ..CardRules::EMPTY
};
const ANIMATE: CardRules = CardRules {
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
        &[Instruction::AnimateTargetsScaledKeepingColors {
            creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
            size: AmountValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 32,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            })),
            keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn spell_kinds_and_colored_land_remain_live_while_size_is_fixed_at_resolution() {
    let spinner = named("Fang of Shigeki");
    let opt = named("Opt");
    let _scope = fixture_rules::activate(&[(spinner, &SPINNER), (opt, &ANIMATE)]);
    let mut game = scenario(P);
    let first = spawn(&mut game, P, spinner, Zone::Battlefield);
    let mut protected = game.clone();
    let creature = put(&mut protected, P, "Grizzly Bears", Zone::Hand);
    cast(&mut protected, creature, None);
    let id = protected.state.stack.last().unwrap().id;
    assert!(!protected.counter_stack_item(id, false));
    // "Spells you control" protects copies but no longer protects stolen spells.
    let mut changed = protected.clone();
    let original = changed.state.stack.last().unwrap().clone();
    let copy = changed.allocate_spell_copy(&original, P);
    let copy_id = copy.id;
    changed.state.stack.push(copy);
    assert!(!changed.counter_stack_item(copy_id, false));
    changed.change_controller(protected.object_ref(creature), P.other());
    assert!(changed.counter_stack_item(id, false));
    protected.move_object(first, Zone::Graveyard);
    assert!(protected.counter_stack_item(id, false));
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    game.set_color_effects(&[land], 8, AnimationDuration::Permanent);
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(land)));
    assert!(game.stack_item_is_counterable(game.state.stack.last().unwrap()));
    let second = spawn(&mut game, P, spinner, Zone::Battlefield);
    settle(&mut game);
    game.move_object(second, Zone::Exile);
    assert_eq!(stats(&game, land), (2, 2));
    assert_eq!(game.object_view(land).kinds, 3);
    assert_eq!(game.object_view(land).colors, 8);
    assert!(game.has_subtype(land, "Forest") && game.has_subtype(land, "Elemental"));
    assert!(
        game.keywords(land)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    assert!(game.expire_animations());
    assert_eq!(game.object_view(land).kinds, 2);
    assert_eq!(game.object_view(land).colors, 8);
}
