pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::DESTROY,
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 2)),
        ],
    ),
    ..CardRules::EMPTY
};
