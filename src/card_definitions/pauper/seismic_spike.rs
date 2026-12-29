pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::DESTROY,
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 0, 2, 0, 0])),
        ],
    ),
    ..CardRules::EMPTY
};
