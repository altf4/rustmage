pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Sliver"),
        }),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    activated: &[ActivatedAbility::cycling_with(
        generic(3),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Wizard"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
