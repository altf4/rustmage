pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::VentureIntoDungeon(&[
            Card::from_catalogue_id(8693),
            Card::from_catalogue_id(8694),
            Card::from_catalogue_id(8695),
        ])],
    }],

    ..CardRules::EMPTY
};
