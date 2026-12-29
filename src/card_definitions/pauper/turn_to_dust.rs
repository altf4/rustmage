pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Equipment"),
        }),
        &[
            Instruction::DESTROY,
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Green, 1)),
        ],
    ),
    ..CardRules::EMPTY
};
