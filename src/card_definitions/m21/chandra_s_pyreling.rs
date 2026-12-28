pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledNoncombatSources,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DOUBLE_STRIKE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
