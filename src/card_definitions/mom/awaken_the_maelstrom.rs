pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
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
                    filter: BattlefieldFilter {
                        kinds: 1,
                        relation: 0,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    },
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(3),
                optional_skip: None,
            },
            Instruction::SelectGroup(1),
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};
