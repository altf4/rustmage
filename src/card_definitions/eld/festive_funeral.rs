pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::GraveyardCards),
            power: -1,
            toughness: -1,
        }],
    ),
    ..CardRules::EMPTY
};
