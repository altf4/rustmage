pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(1)),
            one(TargetRule::OPPONENT),
            &[
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
                Instruction::gain_life(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
