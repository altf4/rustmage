pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::PartySize),
            power: 1,
            toughness: 1,
        }],
    ),
    ..CardRules::EMPTY
};
