pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::draw(2),
            Instruction::discard(1),
        ],
    ),
    ..CardRules::EMPTY
};
