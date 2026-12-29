pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::colorless(2))]),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                life: 1,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::Tap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
