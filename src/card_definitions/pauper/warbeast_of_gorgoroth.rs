pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1,
            relation: CastRelation::You,
            subject: DepartureSubject::SelfOrOtherMatching,
            destinations: &[crate::engine::Zone::Graveyard],
            minimum_power: Some(4),
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::EnsureArmy {
                player: PlayerSet::Controller,
                token: Card(15270),
            },
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
                subtype: &["Orc"],
                remember: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
