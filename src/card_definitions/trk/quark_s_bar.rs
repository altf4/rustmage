// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtLeastTwo,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersUntapped,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "This land deals 1 damage to each opponent.",
                &[Instruction::damage_players(PlayerSet::Opponent, 1)],
            ),
            SpellMode::untargeted("Surveil 1.", &[Instruction::surveil(1)]),
        ])],
    )],
    activated: &[ActivatedAbility::TAP_RED],
    ..CardRules::EMPTY
};
