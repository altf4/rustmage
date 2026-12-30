// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::MayAttachControlledEquipmentUntilNextEndStep {
                recipient: 0,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::UnattachEventObject],
    )],
    ..CardRules::EMPTY
};
