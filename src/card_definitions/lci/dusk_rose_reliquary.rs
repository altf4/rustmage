pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::opposing_permanent(
                CREATURE_KIND | ARTIFACT_KIND,
            )),
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        },
    ],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(
            SacrificeFilter::ARTIFACT_OR_CREATURE,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
