//! Controller-relative snow effects use current characteristics and exact object identity.
use crate::support::*;
use rustmage as _;
use rustmage_core::ability_world::CharacteristicWorld;
use rustmage_core::cards::authored::{CardExtras, CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::UntapControlledSnowPermanents],
    }],
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const OTHER_SNOW: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::OtherControlledSnow(0),
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const SPIRIT: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, OTHER_SNOW)],
    }],
    extras: &CardExtras {
        snow: true,
        scaling_modifiers: &[OTHER_SNOW],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(object(2))),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedSnow],
    }],
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 0,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            exceptions: CopyExceptions {
                add_snow: true,
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const STEAL: CardRules = CardRules {
    effect: Effect::Spell(one(object(0)), &[Instruction::GainControlUntilEndTurn]),
    ..CardRules::EMPTY
};
fn named(n: &str) -> Card {
    Card::from_name(n).unwrap()
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn snow_copy(g: &mut Game, p: Player, model: CardId) -> CardId {
    let id = spawn(g, p, Card::LlanowarElves, Zone::Hand);
    cast(g, id, None);
    passes(g);
    let object = Some(g.object_ref(model));
    act(g, Action::ChooseEntryCopy { object });
    settle(g);
    assert!(g.snow(id));
    id
}
fn enchant(g: &mut Game, p: Player, target: CardId) -> CardId {
    let id = put(g, p, "Blighted Burgeoning", Zone::Hand);
    cast(g, id, Some(Target::Card(target)));
    settle(g);
    id
}

#[test]
fn the_attack_trigger_untaps_its_controllers_current_snow_cohort_even_after_its_source_leaves() {
    let aura = named("Blighted Burgeoning");
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &ATTACKER),
        (Card::LlanowarElves, &COPY),
        (aura, &AURA),
        (Card::Shock, &STEAL),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let ordinary = put(&mut g, p, "Plains", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Battlefield);
    let aura = enchant(&mut g, p, land);
    let copy = snow_copy(&mut g, p, ordinary);
    let enemy = spawn(&mut g, q, Card::HillGiant, Zone::Battlefield);
    for id in [ordinary, land, copy, enemy] {
        g.state.objects[id as usize].tapped = true;
    }
    g.begin_step(Step::Attackers);
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: source });
    act(&mut g, Action::FinishAttackers);
    assert!(g.object_view(source).tapped);
    assert!(!g.state.stack.is_empty());
    let mut intact = g.clone();
    settle(&mut intact);
    for id in [source, land, copy] {
        assert!(!intact.object_view(id).tapped);
    }
    assert!(intact.object_view(ordinary).tapped && intact.object_view(enemy).tapped);
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    g.state.players[p.index()].mana = [8; 6];
    let destroy = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, destroy, Some(Target::Card(aura)));
    passes(&mut g);
    assert!(!g.snow(land));
    let steal = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, steal, Some(Target::Card(enemy)));
    passes(&mut g);
    assert_eq!(g.object_view(enemy).controller, p);
    assert!(g.object_view(enemy).tapped);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(source)));
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert!(!g.object_view(enemy).tapped && !g.object_view(copy).tapped);
    assert!(g.object_view(ordinary).tapped && g.object_view(land).tapped);
}

#[test]
fn the_other_snow_quantity_excludes_the_exact_incarnation_and_tracks_control_and_snow_changes() {
    let aura = named("Blighted Burgeoning");
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SPIRIT),
        (Card::LlanowarElves, &COPY),
        (aura, &AURA),
        (Card::Shock, &STEAL),
    ]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let original = g.object_ref(source);
    assert_eq!(stats(&g, source), (0, 4));
    assert_eq!(g.stat_value(StatValue::ControlledSnow(0), original, p), 1);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let other = put(&mut g, q, "Island", Zone::Battlefield);
    let own_aura = enchant(&mut g, p, land);
    enchant(&mut g, p, other);
    let copy = snow_copy(&mut g, p, land);
    assert_eq!(stats(&g, source), (2, 4));
    let current = g.object_ref(source);
    assert_eq!(
        g.stat_value(StatValue::OtherControlledSnow(2), current, p),
        2
    );
    let steal = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, steal, Some(Target::Card(other)));
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 4));
    assert_eq!(g.object_view(other).controller, p);
    let snap = g.snapshot();
    let remove = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, remove, Some(Target::Card(own_aura)));
    settle(&mut g);
    assert_eq!(stats(&g, source), (2, 4));
    assert!(!g.snow(land) && g.snow(copy));
    g.restore(&snap).unwrap();
    assert_eq!(stats(&g, source), (3, 4));
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(source)));
    settle(&mut g);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_ne!(original, g.object_ref(source));
    assert_eq!(stats(&g, source), (3, 4));
    assert_eq!(
        g.stat_value(StatValue::OtherControlledSnow(0), original, p),
        4
    );
}
