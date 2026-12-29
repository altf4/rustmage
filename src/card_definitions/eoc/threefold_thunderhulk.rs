pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: Counters {
        plus_one: 3,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5267),
            amount: AmountValue::SourcePower,
            tapped: false,
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
