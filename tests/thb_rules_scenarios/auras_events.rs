//! Enchanted objects in targeting, resolution, blocking and attachment events.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const CONDITIONAL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::EnchantedOrEnchantment,
                skip: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const RESTRICTED: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::creature_you_control(),
            predicate: &TargetPredicate::EnchantedOrEnchantment,
        }),
        &[Instruction::GainLife(PlayerSet::Controller, 3)],
    ),
    ..CardRules::EMPTY
};
const EVASION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByEnchantedOrEnchantmentCreatures],
    }],
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledAuraAttachesToOpponentNonland,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 5)],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledAuraAttachesToControlledCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};
const MOVE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(object(32)),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[Instruction::MayMoveAttachmentByGroups {
            attachment: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};

fn research(g: &mut Game, p: Player, recipient: CardId) -> CardId {
    let aura = put(g, p, "Combat Research", Zone::Hand);
    cast(g, aura, Some(Target::Card(recipient)));
    settle(g);
    aura
}

#[test]
fn enchantment_union_checks_target_legality_and_effect_conditions_at_different_times() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Shock").unwrap(), &CONDITIONAL),
        (Card::from_name("Giant Growth").unwrap(), &RESTRICTED),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let creature = put(&mut g, p, "Spirited Companion", Zone::Battlefield);
    let spell = put(&mut g, p, "Giant Growth", Zone::Hand);
    let mut check = g.clone();
    act(&mut check, Action::AnnounceCast { card: spell });
    reject(
        &mut check,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    branch(
        &mut check,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if check.legal_actions().contains(&Action::FinishTargets) {
        act(&mut check, Action::FinishTargets);
    }
    pay(&mut check);
    settle(&mut check);
    assert_eq!(check.state.players[p.index()].life, 23);

    let aura = research(&mut g, p, bear);
    g.change_controller(g.object_ref(aura), p.other());
    let mut phased = g.clone();
    cast(&mut phased, spell, Some(Target::Card(bear)));
    phased.move_object(aura, Zone::Exile);
    settle(&mut phased);
    assert_eq!(phased.state.players[p.index()].life, 20);

    for (target, remove, expect) in [
        (bear, true, false),
        (bear, false, true),
        (creature, true, true),
    ] {
        let mut child = g.clone();
        let pump = put(&mut child, p, "Shock", Zone::Hand);
        cast(&mut child, pump, Some(Target::Card(target)));
        if remove {
            child.move_object(aura, Zone::Exile);
        }
        settle(&mut child);
        if !remove {
            child.move_object(aura, Zone::Exile);
        }
        assert_eq!(
            child.keywords(target).contains(Keywords::INDESTRUCTIBLE),
            expect
        );
        assert_eq!(stats(&child, target).0, stats(&g, target).0 + 2);
    }
}

#[test]
fn blocker_union_excludes_either_quality_and_ignores_aura_control() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EVASION)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enchanted = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let enchantment = put(&mut g, p.other(), "Spirited Companion", Zone::Battlefield);
    let ordinary = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    research(&mut g, p, enchanted);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for blocker in [enchanted, enchantment] {
        reject(&mut g, Action::Block { attacker, blocker });
    }
    branch(
        &mut g,
        Action::Block {
            attacker,
            blocker: ordinary,
        },
    );
}

#[test]
fn aura_attachment_is_observed_on_entry_and_moves_by_the_controller_of_both_objects() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &OBSERVER),
        (Card::from_name("Shock").unwrap(), &MOVE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let first = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = research(&mut g, p, first);
    assert_eq!(g.state.players[p.index()].life, 21);
    for (recipient, expected) in [(second, 22), (enemy, 22), (first, 23)] {
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        announce(
            &mut g,
            spell,
            &[Target::Card(aura), Target::Card(recipient)],
        );
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert_eq!(
            g.object_view(aura).attached_to,
            Some(g.object_ref(recipient))
        );
        assert_eq!(g.state.players[p.index()].life, expected);
        assert_eq!(g.state.players[p.other().index()].life, 20);
    }
}
