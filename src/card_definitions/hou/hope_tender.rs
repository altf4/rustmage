// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::LAND),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            TargetPlan::exactly(2, TargetRule::LAND),
            &[Instruction::ExertCost, Instruction::Untap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
