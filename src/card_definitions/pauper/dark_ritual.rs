pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Black,
            3,
        ))],
    ),
    ..CardRules::EMPTY
};
