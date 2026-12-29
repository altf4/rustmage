// Direct Oracle and pinned XMage behavior; gated pending integration tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SubtypeEntersYouWithOthers {
            subtype: "Forest",
            minimum: 5,
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::grow(Subject::Targets, 3, 3)],
    }],
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};
