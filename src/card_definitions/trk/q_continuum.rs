// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessAtLeastTwo,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersUntapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Target creature gets +1/+1 and gains vigilance until end of turn.",
                targets: one(TargetRule::CREATURE),
                program: &[
                    Instruction::grow(Subject::Targets, 1, 1),
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::VIGILANCE,
                    },
                ],
            },
            SpellMode {
                text: "Surveil 1.",
                targets: TargetPlan::NONE,
                program: &[Instruction::surveil(1)],
            },
        ])],
    }],
    activated: &[ActivatedAbility::TAP_GREEN],
    ..CardRules::EMPTY
};
