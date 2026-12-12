use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SENTRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitBlockerPowerAtMost {
            subject: Subject::Source,
            maximum: 2,
        }],
    }],
    ..CardRules::EMPTY
};
const STRIP: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn resolved_small_blocker_prohibition_follows_exact_attacker_and_live_blocker_power() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &SENTRY), (Card::Shock, &STRIP)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let small = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let big = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let strip = put(&mut g, p, "Shock", Zone::Hand);
    let red = put(&mut g, p, "Mountain", Zone::Battlefield);
    let green = put(&mut g, p, "Forest", Zone::Battlefield);
    let growth = put(&mut g, p, "Giant Growth", Zone::Hand);
    g.begin_step(Step::BeginCombat);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    act(&mut g, Action::TapMana { card: red });
    cast(&mut g, strip, Some(Target::Card(attacker)));
    settle(&mut g);
    assert!(!g.can_block_pair(small, attacker));
    assert!(g.can_block_pair(big, attacker));
    let mut blink = g.clone();
    blink.move_object(attacker, Zone::Exile);
    blink.move_object(attacker, Zone::Battlefield);
    assert!(blink.observe(p).blocker_power_ceilings.is_empty());
    act(&mut g, Action::TapMana { card: green });
    cast(&mut g, growth, Some(Target::Card(small)));
    settle(&mut g);
    assert!(g.can_block_pair(small, attacker));
}

const ORIENTATION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledUntappedCreatureKeywords {
                other: true,
                keywords: Keywords::HEXPROOF,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledTappedKeywords {
                other: true,
                keywords: Keywords::DEATHTOUCH,
            }],
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn other_creature_keyword_grants_track_tapping_and_provider_ability_loss() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &ORIENTATION), (Card::Shock, &STRIP)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let mine = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    assert!(g.keywords(mine).contains(Keywords::HEXPROOF));
    for id in [enemy, source] {
        assert!(
            !g.keywords(id)
                .intersects(Keywords::HEXPROOF.union(Keywords::DEATHTOUCH))
        );
    }
    g.tap_objects(&[mine]);
    assert!(g.keywords(mine).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(mine).contains(Keywords::HEXPROOF));
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(source)));
    settle(&mut g);
    assert!(!g.keywords(mine).contains(Keywords::DEATHTOUCH));
}

const VAMPIRE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OtherSubtypeEntryCountersAfterOpponentLifeLoss {
                subtype: "Vampire",
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
#[test]
fn conditional_entry_counters_check_prior_opposing_life_loss_and_controller() {
    let provider = Card::from_name("Vampire Nighthawk").unwrap();
    let _r = fixture_rules::activate(&[(provider, &VAMPIRE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Vampire Nighthawk", Zone::Hand);
    cast(&mut g, first, None);
    settle(&mut g);
    let second = put(&mut g, p, "Vampire Interloper", Zone::Hand);
    cast(&mut g, second, None);
    settle(&mut g);
    assert_eq!(g.counter_count(second, CounterKind::PlusOne), 0);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(p.other())));
    settle(&mut g);
    assert!(g.state.players[p.other().index()].life_lost_this_turn > 0);
    for (owner, name, count) in [
        (p.other(), "Vampire Interloper", 0),
        (p, "Bear Cub", 0),
        (p, "Vampire Nighthawk", 1),
        (p, "Vampire Interloper", 2),
    ] {
        let card = put(&mut g, owner, name, Zone::Hand);
        let movement = g.entry_move(card, Zone::Battlefield, false);
        g.stage_entries(vec![movement], None);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), count);
    }
}
