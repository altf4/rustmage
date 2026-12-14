use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const POWER_COHORT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 64,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        &[Instruction::PermanentsDealPowerDamageAtLeast {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            exclude_source: false,
            minimum: 4,
        }],
    ),
    ..CardRules::EMPTY
};
const GRANT_PERMANENTS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantControlledSubtypeActivationUntilEndOfTurn {
                subtype: "Equipment",
                ability: 0,
            },
        ],
    ),
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        }),
        program: &[Instruction::Destroy],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::AnimateTargets(AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Additional(&["Golem"]),
            base: Some((3, 3)),
            keywords: Keywords::HASTE,
            duration: AnimationDuration::EndOfTurn,
        })],
    ),
    ..CardRules::EMPTY
};

#[test]
fn power_sweep_uses_current_friendly_sources_and_each_sources_power() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &POWER_COHORT)]);
    let player = Player::P1;
    let mut root = scenario(player);
    let spell = put(&mut root, player, "Shock", Zone::Hand);
    let four = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    root.add_counter(four, CounterKind::PlusOne, 2);
    let three = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut root, player.other(), "Hill Giant", Zone::Battlefield);
    root.add_counter(opposing, CounterKind::PlusOne, 3);
    let walker = put(
        &mut root,
        player.other(),
        "Liliana of the Veil",
        Zone::Battlefield,
    );
    root.add_counter(walker, CounterKind::Loyalty, 12);
    cast(&mut root, spell, Some(Target::Card(walker)));
    let mut stronger = root.clone();
    stronger.add_counter(three, CounterKind::PlusOne, 2);
    for (branch, loyalty) in [(&mut root, 8), (&mut stronger, 3)] {
        settle(branch);
        assert_eq!(branch.counter_count(walker, CounterKind::Loyalty), loyalty);
    }
}

fn grant_action(game: &Game, card: CardId) -> Option<Action> {
    game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::AnnounceSelfGrantedAbility { source, .. } if source.card == card)
    })
}

#[test]
fn temporary_subtype_grant_captures_noncreatures_and_destroy_rechecks_the_live_power() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &GRANT_PERMANENTS), (Card::Shock, &ANIMATE)]);
    let player = Player::P0;
    let mut root = scenario(player);
    let source = put(&mut root, player, "Short Bow", Zone::Battlefield);
    let offside = put(&mut root, player.other(), "Short Bow", Zone::Battlefield);
    let smaller = put(
        &mut root,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let equal = put(&mut root, player.other(), "Hill Giant", Zone::Battlefield);
    let grant = put(&mut root, player, "Opt", Zone::Hand);
    cast(&mut root, grant, None);
    settle(&mut root);
    assert!(!root.is_creature(source));
    let late = put(&mut root, player, "Short Bow", Zone::Battlefield);
    let rows = root.observe(player).self_granted_abilities.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].recipient, root.object_ref(source));
    let animator = put(&mut root, player, "Shock", Zone::Hand);
    cast(&mut root, animator, Some(Target::Card(source)));
    settle(&mut root);
    assert!(grant_action(&root, offside).is_none());
    assert!(grant_action(&root, late).is_none());
    let action = grant_action(&root, source).unwrap();
    act(&mut root, action);
    let select = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut root, select(equal));
    act(&mut root, select(smaller));
    pay(&mut root);
    let mut changed = root.clone();
    changed.add_counter(smaller, CounterKind::PlusOne, 1);
    settle(&mut changed);
    assert_eq!(changed.object_view(smaller).zone, Zone::Battlefield);
    root.move_object(source, Zone::Graveyard);
    settle(&mut root);
    assert_eq!(root.object_view(smaller).zone, Zone::Graveyard);
}
