// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CounterPlacedByYou {
            kind: CounterKind::MinusOne,
            filter: CountFilter {
                zone: CountZone::Battlefield,
                relation: -1,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(17522),
            amount: AmountValue::CounterPlacementAmount,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
