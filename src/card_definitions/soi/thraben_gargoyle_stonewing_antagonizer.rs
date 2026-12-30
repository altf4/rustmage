pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DEFENDER,
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(6)),
        &[Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};
