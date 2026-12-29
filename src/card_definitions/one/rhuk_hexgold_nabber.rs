pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_if(OptionalCondition::EventEquipmentCanAttach, 1),
            Instruction::AttachEventEquipmentToSource,
        ],
    }],
    ..CardRules::EMPTY
};
