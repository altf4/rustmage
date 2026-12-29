// Pinned XMage: entry-time untapped status chooses the modal trigger.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtLeastTwo,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersUntapped,
        &[Instruction::modal(&[
            SpellMode::untargeted("You gain 2 life.", &[Instruction::gain_life(2)]),
            SpellMode::untargeted("Surveil 1.", &[Instruction::surveil(1)]),
        ])],
    )],
    activated: &[ActivatedAbility::TAP_WHITE],
    ..CardRules::EMPTY
};
