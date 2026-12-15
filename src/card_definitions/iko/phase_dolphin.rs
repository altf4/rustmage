pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: -1,
                other: true,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Attacking,
        }),
        // Cover every signed power with turn restrictions. Losing abilities
        // later in combat must not allow a blocker.
        program: &[
            Instruction::RestrictBlockerPower {
                group: 0,
                minimum: 0,
            },
            Instruction::ProhibitBlockerPowerAtMost {
                subject: Subject::Targets,
                maximum: -1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
