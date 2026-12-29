pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(1)),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
