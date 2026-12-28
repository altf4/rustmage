const PLACE_STUN: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::CountersOnTarget {
        group: 0,
        kind: CounterKind::Stun,
        amount: 1,
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter::ANY,
    amount: AmountValue::Fixed(1),
    optional_skip: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[Instruction::Tap, PLACE_STUN, PLACE_STUN],
    ),
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
