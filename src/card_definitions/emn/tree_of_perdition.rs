pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 13),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OPPONENT),
        &[Instruction::ExchangeTargetLifeWithSourceToughness],
    )],
    ..CardRules::EMPTY
};
