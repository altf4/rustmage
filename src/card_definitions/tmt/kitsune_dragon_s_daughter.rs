// Complete typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::CREATURE,
                        predicate: &TargetPredicate::OtherThanSource,
                    },
                    constraint: TargetGroupConstraint::DifferentControllers,
                },
                min: 2,
                max: 2,
            }),
            program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
        },
        TriggeredAbility {
            condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::CREATURE,
                        predicate: &TargetPredicate::OtherThanSource,
                    },
                    constraint: TargetGroupConstraint::DifferentControllers,
                },
                min: 2,
                max: 2,
            }),
            program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
        },
    ],
    ..CardRules::EMPTY
};
