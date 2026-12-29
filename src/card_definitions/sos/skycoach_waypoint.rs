// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            one(TargetRule::CREATURE),
            &[Instruction::Prepare {
                subject: Subject::Targets,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
