// Complete pinned Oracle and XMage back face.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[
            Instruction::may_pay(&[ResolutionCost::mana(ManaCost::BLUE)], 1),
            Instruction::TransformSource,
        ],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            -1,
            TargetPlan::NONE,
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::may_recover_milled(MilledFilter::Permanent),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5474), 2)],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::NONE,
            &[Instruction::CreateEmblemForChosenCreatureType(Card(5475))],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
