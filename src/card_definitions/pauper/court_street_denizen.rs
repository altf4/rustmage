pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::CreatureWithColor(
            ChoiceColor::White,
        )),
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Tap],
    }],
    ..CardRules::EMPTY
};
