pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::SourceOr(
            &EntryPredicate::LegendaryCreature,
        )),
        targets: one(TargetRule::in_your_graveyard(16)),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
