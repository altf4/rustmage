pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastFromOwnHand,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnNonlandsWithoutSubtypes(&[
            "Giant", "Wizard",
        ])],
    }],
    ..CardRules::EMPTY
};
