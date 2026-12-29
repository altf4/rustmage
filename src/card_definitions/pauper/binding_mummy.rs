pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::SubtypeAny(&[
            "Zombie",
        ])),
        targets: one(object(1 | 16)),
        program: &[Instruction::May { skip: 1 }, Instruction::Tap],
    }],
    ..CardRules::EMPTY
};
