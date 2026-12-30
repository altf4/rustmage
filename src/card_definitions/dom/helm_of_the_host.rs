pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::CreateNonlegendaryEquippedCopyWithKeywords(
            Keywords::HASTE,
        )],
    )],
    activated: &[ActivatedAbility::equip(generic(5))],
    ..CardRules::EMPTY
};
