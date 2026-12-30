pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras::TRANSFORMING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::LookAtLibraryTops(PlayerSet::Controller),
            Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
            Instruction::RevealTopTransformSourceIf(LibrarySelectionFilter::Kinds(
                INSTANT_OR_SORCERY,
            )),
        ],
    )],
    ..CardRules::EMPTY
};
