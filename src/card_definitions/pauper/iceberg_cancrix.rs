pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::Snow),
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(2)),
        ],
    }],
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
