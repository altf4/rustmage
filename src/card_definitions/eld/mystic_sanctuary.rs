pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtypeCount {
        subtype: "Island",
        minimum: 3,
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersUntapped,
        targets: one(TargetRule::in_your_graveyard(4 | 8)),
        program: &[Instruction::May { skip: 1 }, Instruction::TopLibrary],
    }],
    ..CardRules::EMPTY
};
