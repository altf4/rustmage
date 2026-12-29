pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::RememberPrior),
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    }],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
