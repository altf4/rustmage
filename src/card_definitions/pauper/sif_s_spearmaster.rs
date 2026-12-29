pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OPPONENT),
        &[Instruction::Damage(AmountValue::SourcePower)],
    )],
    ..CardRules::EMPTY
};
