pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherControlledNontokenPermanentWithSubtypeDies(&[
            "Elf",
            "Berserker",
        ]),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1), Instruction::lose_life(1)],
    }],
    ..CardRules::EMPTY
};
