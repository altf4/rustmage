// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[
            Instruction::RemoveTargetAbilitiesUntilEndOfTurn,
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(0),
                toughness: Some(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};
