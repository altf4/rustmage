pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::one(TargetRule::opposing_permanent(0)),
        ]),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::PutHandFiltered {
                filter: SearchFilter::Artifact,
                skip: 0,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::CreateCopyOfRememberedPermanent,
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::CounterDistribution {
                    kind: CounterKind::PlusOne,
                    filter: BattlefieldFilter::YOUR_CREATURE,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(3),
                optional_skip: None,
            },
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
