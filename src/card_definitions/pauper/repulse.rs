pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::ReturnToHand, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
