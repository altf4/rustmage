pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::MENACE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
