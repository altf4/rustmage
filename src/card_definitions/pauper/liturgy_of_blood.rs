pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Destroy,
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 3, 0, 0, 0])),
        ],
    ),
    ..CardRules::EMPTY
};
