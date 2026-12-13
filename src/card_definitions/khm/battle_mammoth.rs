pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentTargetsControlledPermanent,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 0, 2, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
