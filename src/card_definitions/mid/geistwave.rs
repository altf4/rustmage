pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::ReturnToHand,
            Instruction::DrawIfTargetController,
        ],
    ),
    ..CardRules::EMPTY
};
