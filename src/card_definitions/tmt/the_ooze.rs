// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND,
            relation: CastRelation::You,
            counters: DepartureCounters::Kind(CounterKind::PlusOne),
            ..DepartureRule::ANY
        }),
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5278),
            amount: AmountValue::DepartureCounterCount(CounterKind::PlusOne),
            tapped: false,
        }],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::EXILE,
            Instruction::create_tokens(Card(5278), 1),
        ],
    )],
    ..CardRules::EMPTY
};
