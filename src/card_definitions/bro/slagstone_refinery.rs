pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOrOtherMatching,
            relation: CastRelation::You,
            kinds: 16,
            nontoken: true,
            destinations: &[
                rustmage_core::engine::Zone::Graveyard,
                rustmage_core::engine::Zone::Exile,
            ],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensFor {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(6972),
            amount: 1,
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};
