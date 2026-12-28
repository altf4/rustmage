pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrowScaled {
            subject: Subject::Targets,
            power: 1,
            toughness: 1,
            amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::Green)),
        }],
    ),
    ..CardRules::EMPTY
};
