pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::ScheduleStepWithTargetsAndSacrifices {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                ability: 0,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ReturnDelayedObjectsUnderControl],
    )],
    ..CardRules::EMPTY
};
