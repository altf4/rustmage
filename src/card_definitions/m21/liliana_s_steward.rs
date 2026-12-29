pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            one(TargetRule::OPPONENT),
            &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
