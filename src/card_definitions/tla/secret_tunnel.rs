// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    keywords: Keywords::CANT_BE_BLOCKED,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(4)),
            TargetPlan::exactly(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::YOUR_CREATURE,
                    constraint: TargetGroupConstraint::SharedCreatureType,
                },
            ),
            &[Instruction::cannot_be_blocked(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
