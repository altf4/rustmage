pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[
        ActivatedAbility::tap(&[Instruction::MayPutHandLand {
            tapped: false,
            skip: 0,
        }]),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[Instruction::SetResolvedBaseStats {
                subject: Subject::Source,
                power: Some(ResolvedStatValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Town"),
                    ..CountFilter::controlled(0)
                }))),
                toughness: None,
            }],
        ),
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
