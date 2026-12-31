pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::create_tokens(Card(18694), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Elemental"],
                subject: DepartureSubject::SelfOrOtherMatching,
                ..DepartureRule::YOUR_PERMANENT_DIES
            }),
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
        },
    ],
    ..CardRules::EMPTY
};
