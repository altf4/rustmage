pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE),
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
