pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(2, TargetRule::in_your_graveyard(0)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
