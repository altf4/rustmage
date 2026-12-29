pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            5,
        ))],
    ),
    ..CardRules::EMPTY
};
