pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::LookTargetHand, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
