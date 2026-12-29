pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::GRAVEYARD_CARDS),
            power: -1,
            toughness: -1,
        }],
    ),
    ..CardRules::EMPTY
};
