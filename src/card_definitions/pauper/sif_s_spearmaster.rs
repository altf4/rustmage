pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OPPONENT),
        &[Instruction::damage_amount(AmountValue::SourcePower)],
    )],
    ..CardRules::EMPTY
};
