pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::WHITE),
            &[Instruction::gain_life(2)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::BLUE),
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
    ],
    ..CardRules::EMPTY
};
