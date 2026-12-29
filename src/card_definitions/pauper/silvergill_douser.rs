pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::CountUnion(&[
                CountFilter {
                    subtype: Some("Merfolk"),
                    ..CountFilter::controlled(0)
                },
                CountFilter {
                    subtype: Some("Faerie"),
                    ..CountFilter::controlled(0)
                },
            ])),
            power: -1,
            toughness: 0,
        }],
    )],
    ..CardRules::EMPTY
};
