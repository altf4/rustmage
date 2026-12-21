pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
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
        program: &[Instruction::GrowResolved {
            subject: Subject::Targets,
            value: ResolvedStatValue::SourcePower,
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};
