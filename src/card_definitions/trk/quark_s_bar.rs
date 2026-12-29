// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtLeastTwo,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersUntapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "This land deals 1 damage to each opponent.",
                targets: TargetPlan::NONE,
                program: &[Instruction::damage_players(PlayerSet::Opponent, 1)],
            },
            SpellMode {
                text: "Surveil 1.",
                targets: TargetPlan::NONE,
                program: &[Instruction::surveil(1)],
            },
        ])],
    }],
    activated: &[ActivatedAbility::TAP_RED],
    ..CardRules::EMPTY
};
