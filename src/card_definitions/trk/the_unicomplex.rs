// Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtLeastTwo,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersUntapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Put target creature card from your graveyard on top of your library.",
                targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
                program: &[Instruction::TopLibrary],
            },
            SpellMode {
                text: "Surveil 1.",
                targets: TargetPlan::NONE,
                program: &[Instruction::surveil(1)],
            },
        ])],
    }],
    activated: &[ActivatedAbility::TAP_BLACK],
    ..CardRules::EMPTY
};
