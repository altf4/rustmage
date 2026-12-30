pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Cleric"],
            subject: DepartureSubject::SelfOrOtherMatching,
            ..DepartureRule::YOUR_PERMANENT_DIES
        }),
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Cleric"),
            },
            predicate: &TargetPredicate::ManaValueLessThanEvent { other: false },
        }),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
