pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Warrior"]),
        )),
        targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        program: &[
            Instruction::may(3),
            Instruction::exile_counted(CREATURE_KIND),
            Instruction::if_any_counted(1),
            Instruction::gain_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
