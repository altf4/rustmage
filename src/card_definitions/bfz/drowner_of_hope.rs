pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEnters,
        &[Instruction::create_tokens(Card(15990), 2)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Eldrazi"),
                additional_subtype: Some("Scion"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
