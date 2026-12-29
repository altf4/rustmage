pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE),
        &[Instruction::cannot_be_blocked(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
