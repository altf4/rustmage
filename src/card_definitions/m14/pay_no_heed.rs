pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventChosenSourceDamageThisTurn],
    ),
    ..CardRules::EMPTY
};
