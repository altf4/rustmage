pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::GrantTargetTriggerUntilEndOfTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SourceDealtDamage),
        targets: one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::EquipmentAttachedToSource,
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
