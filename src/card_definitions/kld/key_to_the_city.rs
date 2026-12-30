pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesUntapped,
        &[Instruction::may_pay_generic::<2>(1), Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            discard: true,
            ..ActivationCost::TAP
        },
        TargetPlan::Single(TargetSpec::up_to(1, TargetRule::CREATURE)),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::CANT_BE_BLOCKED,
        }],
    )],
    ..CardRules::EMPTY
};
