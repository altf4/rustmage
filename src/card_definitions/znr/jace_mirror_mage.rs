pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        kicker_cost: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfKicked,
        &[Instruction::CreateSourceCopyWithStartingLoyalty {
            loyalty: 1,
            nonlegendary: true,
        }],
    )],
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::scry(2)]),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::DrawRevealAndRemoveSourceLoyalty],
        ),
    ],
    ..CardRules::EMPTY
};
