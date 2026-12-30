pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)),
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    ..CardRules::EMPTY
};
