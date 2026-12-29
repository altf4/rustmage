// Direct typed behavior from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
        &[Instruction::draw(1)],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5258), 1)],
        ),
        ActivatedAbility::loyalty(
            -4,
            TargetPlan::NONE,
            &[Instruction::sacrifice(
                PlayerSet::Each,
                SacrificeFilter::CREATURE,
                2,
            )],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::KeepOneOfEachPermanentType],
        ),
    ],
    ..CardRules::EMPTY
};
