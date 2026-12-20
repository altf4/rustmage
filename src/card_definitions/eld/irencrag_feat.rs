pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 7, 0, 0])),
            Instruction::LimitFurtherControllerSpellsThisTurn(1),
        ],
    ),
    ..CardRules::EMPTY
};
