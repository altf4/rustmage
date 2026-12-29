pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::draw(1), Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};
