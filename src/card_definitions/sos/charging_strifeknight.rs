pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::TAP
        },
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
