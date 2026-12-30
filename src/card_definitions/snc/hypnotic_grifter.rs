pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[Instruction::connive(Subject::Source, 1)],
    )],
    ..CardRules::EMPTY
};
