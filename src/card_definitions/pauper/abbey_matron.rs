pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::WHITE),
        &[Instruction::grow(Subject::Source, 0, 3)],
    )],
    ..CardRules::EMPTY
};
