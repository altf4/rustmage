pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Boast,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::exile_and_play_this_turn(1)],
        )
    }],
    ..CardRules::EMPTY
};
