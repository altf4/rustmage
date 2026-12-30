pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::PLAYER),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
