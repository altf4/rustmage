// Complete typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::exactly(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::OTHER_CREATURE,
                    constraint: TargetGroupConstraint::DifferentControllers,
                },
            ),
            program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
        },
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::exactly(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::OTHER_CREATURE,
                    constraint: TargetGroupConstraint::DifferentControllers,
                },
            ),
            program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
        },
    ],
    ..CardRules::EMPTY
};
