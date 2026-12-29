pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtypeCount {
        subtype: "Swamp",
        minimum: 3,
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersUntapped,
        targets: one(TargetRule::in_your_graveyard(1)),
        program: &[Instruction::May { skip: 1 }, Instruction::TopLibrary],
    }],
    ..CardRules::EMPTY
};
