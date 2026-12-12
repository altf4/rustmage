pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeEntersIfCastByController("Aura"),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SearchUniquelyNamedAuraForSourceAtMostEventManaValue,
        ],
    }],
    ..CardRules::EMPTY
};
