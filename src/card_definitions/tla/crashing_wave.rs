// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::UpToTargets(AmountValue::ChosenX),
            Instruction::Tap(Subject::Targets),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::CounterDistribution {
                    kind: CounterKind::Stun,
                    filter: BattlefieldFilter {
                        tapped: Some(true),
                        ..BattlefieldFilter::OPPOSING_CREATURE
                    },
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(3),
                optional_skip: None,
            },
        ],
    ),
    extras: &CardExtras {
        waterbend_additional: Some(WaterbendAdditional::RequiredX),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
