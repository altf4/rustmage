pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrowScaled {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::ControllerDomain),
            power: 1,
            toughness: 1,
        }],
    ),
    ..CardRules::EMPTY
};
