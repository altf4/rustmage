pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::DESTROY,
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Black, 3)),
        ],
    ),
    ..CardRules::EMPTY
};
