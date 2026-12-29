pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&[
            "Assassin",
            "Mercenary",
            "Pirate",
            "Rogue",
            "Warlock",
        ])),
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
