pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
