pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16)),
        &[
            Instruction::Destroy,
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 0, 3, 0])),
        ],
    ),
    ..CardRules::EMPTY
};
