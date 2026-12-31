pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),

    triggers: &[TriggeredAbility::attacks(&[
        Instruction::ReduceNextSpellCostThisTurn(1),
    ])],

    ..CardRules::EMPTY
};
