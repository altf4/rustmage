// Complete pinned Oracle and XMage behavior, with actual card-specific outcome proof.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5249),
            amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                CREATURE_KIND | ARTIFACT_KIND,
            ))),
            tapped: false,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Insect"],
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
