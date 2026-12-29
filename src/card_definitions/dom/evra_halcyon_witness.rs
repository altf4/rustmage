pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(4)),
        &[Instruction::ExchangeLifeWithSourcePower],
    )],
    ..CardRules::EMPTY
};
