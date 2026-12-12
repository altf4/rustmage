use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::{cards::*, engine::*};

const OPTIONAL: TargetSpec = TargetSpec {
    rule: TargetRule::Grouped {
        base: &TargetRule::Creature,
        constraint: TargetGroupConstraint::OptionalOtherThanEarlierGroups,
    },
    min: 0,
    max: 1,
};
const DISJOINT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::Creature), OPTIONAL, OPTIONAL]),
        &[
            Instruction::GrowTargetGroup {
                group: 0,
                power: 3,
                toughness: 3,
            },
            Instruction::GrowTargetGroup {
                group: 1,
                power: 2,
                toughness: 2,
            },
            Instruction::GrowTargetGroup {
                group: 2,
                power: 1,
                toughness: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
#[test]
fn all_preceding_occurrences_exclude_their_targets_when_a_middle_group_is_skipped_or_lost() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &DISJOINT), (opt, &COPY)]);
    let p = Player::P0;
    for skip in [false, true] {
        let mut g = scenario(p);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        let [a, b, c] = [p, p.other(), p]
            .map(|owner| spawn(&mut g, owner, Card::GrizzlyBears, Zone::Battlefield));
        let pick = |id| Action::ChooseTarget {
            target: Target::Card(id),
        };
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, pick(a));
        reject(&mut g, pick(a));
        if skip {
            act(&mut g, Action::FinishTargets);
        } else {
            act(&mut g, pick(b));
        }
        reject(&mut g, pick(a));
        if !skip {
            reject(&mut g, pick(b));
        }
        act(&mut g, pick(c));
        pay(&mut g);
        if !skip {
            let mut branch = g.clone();
            let copier = spawn(&mut branch, p, opt, Zone::Hand);
            cast(&mut branch, copier, Some(Target::Spell(spell)));
            act(&mut branch, Action::Pass);
            act(&mut branch, Action::Pass);
            act(
                &mut branch,
                Action::SetStackTarget {
                    index: 0,
                    target: Target::Card(c),
                },
            );
            reject(&mut branch, Action::FinishStackTargets);
            act(
                &mut branch,
                Action::SetStackTarget {
                    index: 2,
                    target: Target::Card(a),
                },
            );
            assert!(branch.legal_actions().contains(&Action::FinishStackTargets));
            g.move_object(b, Zone::Hand);
        }
        settle(&mut g);
        assert_eq!(stats(&g, a), (5, 5));
        assert_eq!(stats(&g, c), (3, 3));
    }
}

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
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
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentProtectionFromSubtype(
            "Vampire",
        )],
    }],
    ..CardRules::EMPTY
};
#[test]
fn attached_subtype_protection_follows_exact_bearer_and_ability_timestamps() {
    let aura = Card::from_name("Blanchwood Armor").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &AURA)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let bearer = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let source = spawn(&mut g, p, aura, Zone::Hand);
    let kindred = put(&mut g, p, "Crib Swap", Zone::Hand);
    cast(&mut g, source, Some(Target::Card(bearer)));
    settle(&mut g);
    assert!(g.protected_from_subtype(bearer, |typ| typ == "Vampire"));
    assert!(!g.protected_from_subtype(source, |typ| typ == "Vampire"));
    reject(&mut g, Action::AnnounceCast { card: kindred });
    let mut blank = g.clone();
    blank.remove_abilities_exact(
        &[blank.object_ref(bearer)],
        blank.object_ref(source),
        p,
        AnimationDuration::EndOfTurn,
    );
    assert!(!blank.protected_from_subtype(bearer, |typ| typ == "Vampire"));
    let exact = g.object_ref(source);
    g.move_object(source, Zone::Hand);
    g.move_object(bearer, Zone::Hand);
    g.move_object(bearer, Zone::Battlefield);
    assert_ne!(g.object_ref(source), exact);
    assert!(!g.protected_from_subtype(bearer, |typ| typ == "Vampire"));
}

const FORM: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ControlledCreaturesWithCounter(CounterKind::PlusOne),
    condition: None,
    power: Some(LiveStatValue::Fixed(4)),
    toughness: Some(LiveStatValue::Fixed(4)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::FLYING,
    cannot_block_subtype: None,
};
const SUMMONS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::ControlledCreatureWithCounterSubtype {
                counter: CounterKind::PlusOne,
                subtype: "Angel",
            },
            StaticAbilityFragment::LiveBase(0, FORM),
            StaticAbilityFragment::LiveKeywords(0, FORM),
        ],
    }],
    extras: &CardExtras {
        live_static_effects: &[FORM],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn counter_form_keeps_printed_types_adds_counter_after_base_and_follows_control() {
    let enchant = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(enchant, &SUMMONS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let rival = spawn(&mut g, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let provider = spawn(&mut g, p, enchant, Zone::Battlefield);
    let check = |g: &Game, id, base, angel| {
        assert_eq!(stats(g, id), base);
        assert_eq!(g.has_subtype(id, "Angel"), angel);
        assert_eq!(g.keywords(id).contains(Keywords::FLYING), angel);
    };
    check(&g, bear, (2, 2), false);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    g.add_counter(rival, CounterKind::PlusOne, 2);
    check(&g, bear, (5, 5), true);
    check(&g, rival, (4, 3), false);
    assert!(g.has_subtype(bear, "Bear"));
    g.record_control(g.object_ref(provider), p.other(), None);
    check(&g, bear, (3, 3), false);
    check(&g, rival, (6, 6), true);
    g.remove_all_counters(rival);
    check(&g, rival, (2, 1), false);
}
