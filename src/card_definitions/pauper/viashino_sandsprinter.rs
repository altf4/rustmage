pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_END_STEP,
        &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
    )],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Red],
    ))],
    ..CardRules::EMPTY
};
