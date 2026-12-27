pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 3, 0, 0, 0,
        ]))],
    ),
    ..CardRules::EMPTY
};
