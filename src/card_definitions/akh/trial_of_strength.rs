// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(
            Card::from_catalogue_id(17523),
            1,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::subtypes(&["Cartouche"])),
            &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        ),
    ],
    ..CardRules::EMPTY
};
