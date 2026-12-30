pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LandCardEntersYourGraveyard,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::up_to(3, TargetRule::in_your_graveyard(LAND_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::PlusOne), 3)),
            ..ActivationCost::ZERO
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    ..CardRules::EMPTY
};
