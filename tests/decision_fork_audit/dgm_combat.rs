use super::*;

const OPTIONAL: TargetSpec = TargetSpec {
    rule: TargetRule::CREATURE,
    min: 0,
    max: 1,
};
const ORDERS: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        targets: TargetPlan::Groups(&[OPTIONAL, OPTIONAL]),
        program: &[
            Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::AttackOrBlock,
                duration: CombatRequirementDuration::ThisCombat,
            },
            Instruction::SelectGroup(1),
            Instruction::ProhibitAttacksThisCombat(Subject::Targets),
            Instruction::ProhibitBlocksThisCombat(Subject::Targets),
        ],
    }],
    ..opener(2, 2)
};
const SOLO: CardRules = CardRules {
    keywords: Keywords::HASTE.union(Keywords::DOUBLE_STRIKE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CanAttackOnlyAlone],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksPlayerAndIsUnblocked,
        &[
            Instruction::SetPlayersLife {
                players: PlayerSet::EventPlayer,
                value: ResolvedStatValue::Fixed(1),
            },
            Instruction::AssignNoCombatDamageThisCombat(Subject::Source),
        ],
    )],
    ..opener(1, 4)
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub"])
        .rules("Grizzly Bears", &ORDERS)
        .rules("Bear Cub", &SOLO)
        .begin(audit);
    t.open();
    t.until(K::Targets);
    t.target_card("Bear Cub");
    t.target_card("Grizzly Bears");
    t.until(K::Attackers);
    let card = t.id("Bear Cub");
    let other = t.id("Grizzly Bears");
    t.reject(Action::FinishAttackers);
    t.reject(Action::Attack { card: other });
    t.act(Action::Attack { card });
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    t.act(Action::FinishBlockers);
    t.pass();
    for step in [Step::FirstStrikeDamage, Step::CombatDamage] {
        for player in [P0, P1] {
            let view = t.game().observe(player);
            assert_eq!(
                view.no_combat_damage_assignment,
                [t.game().object_ref(card)]
            );
            assert_eq!(view.cannot_attack_this_combat, [t.game().object_ref(other)]);
            assert_eq!(view.cannot_block_this_combat, [t.game().object_ref(other)]);
        }
        t.pass();
        assert_eq!(t.game().state.step, step);
        assert_eq!(t.game().state.players[P1.index()].life, 1);
    }
    t.pass();
    t.pass();
    assert_eq!(t.game().state.step, Step::Main2);
    assert!(t.game().observe(P1).no_combat_damage_assignment.is_empty());
}
