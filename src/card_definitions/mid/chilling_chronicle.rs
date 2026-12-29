pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::TransformSource,
        ],
    )],
    ..CardRules::EMPTY
};
