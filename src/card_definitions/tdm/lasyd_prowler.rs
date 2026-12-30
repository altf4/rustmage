// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::Mill(
            PlayerSet::Controller,
            MillAmount::Amount(AmountValue::Stat(StatValue::CONTROLLER_LANDS)),
        ),
    ])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    LAND_KIND,
                ))),
            }],
        )
    }],
    ..CardRules::EMPTY
};
