pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::kinds(LAND_KIND)),
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
