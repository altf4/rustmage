// Direct typed behavior from complete Oracle, XMage and current counter rules.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Blight(1),
            players: PlayerSet::Controller,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Any,
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
            &[Instruction::exile_for_play(
                AmountValue::DeathEventCounterTotal,
                ExileWindow::UntilNextEndStep,
            )],
        ),
    ],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
