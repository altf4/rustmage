pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -1,
            toughness: -1,
            amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
        }],
    ),
    ..CardRules::EMPTY
};
