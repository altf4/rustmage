pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::LookTargetHand, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
