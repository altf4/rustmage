pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[Instruction::GrowResolved {
            subject: Subject::Targets,
            value: ResolvedStatValue::SourcePower,
            power: 1,
            toughness: 0,
        }],
    }],
    extras: &CardExtras {
        prototype: Some(Card::from_catalogue_id(6964)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
