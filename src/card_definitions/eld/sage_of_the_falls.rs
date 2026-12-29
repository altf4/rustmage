pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::CreatureWithoutSubtype("Human"),
        )),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    }],
    ..CardRules::EMPTY
};
