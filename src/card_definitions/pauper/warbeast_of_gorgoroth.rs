pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOrOtherMatching,
            minimum_power: Some(4),
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ensure_army(Card(15270)),
            Instruction::amass(&["Orc"], 2),
        ],
    }],
    ..CardRules::EMPTY
};
