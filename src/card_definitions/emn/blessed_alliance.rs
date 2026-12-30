// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Gain four life",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            program: &[Instruction::GainLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(4),
            )],
        },
        SpellMode {
            text: "Untap up to two creatures",
            targets: TargetPlan::Single(TargetSpec::up_to(2, TargetRule::CREATURE)),
            program: &[Instruction::Untap(Subject::Targets)],
        },
        SpellMode {
            text: "Gain four life + Untap up to two creatures",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::up_to(2, TargetRule::CREATURE),
            ]),
            program: &[
                Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
                Instruction::SelectGroup(1),
                Instruction::Untap(Subject::Targets),
            ],
        },
        SpellMode {
            text: "Opponent sacrifices an attacking creature",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeCurrentAttacker,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        },
        SpellMode {
            text: "Gain four life + Opponent sacrifices an attacking creature",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
                Instruction::SelectGroup(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeCurrentAttacker,
                    players: PlayerSet::Targeted,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
            ],
        },
        SpellMode {
            text: "Untap up to two creatures + Opponent sacrifices an attacking creature",
            targets: TargetPlan::Groups(&[
                TargetSpec::up_to(2, TargetRule::CREATURE),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::Untap(Subject::Targets),
                Instruction::SelectGroup(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeCurrentAttacker,
                    players: PlayerSet::Targeted,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
            ],
        },
        SpellMode {
            text: "Gain four life + Untap up to two creatures + Opponent sacrifices an attacking creature",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::PLAYER),
                TargetSpec::up_to(2, TargetRule::CREATURE),
                TargetSpec::one(TargetRule::OPPONENT),
            ]),
            program: &[
                Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
                Instruction::SelectGroup(1),
                Instruction::Untap(Subject::Targets),
                Instruction::SelectGroup(2),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::SacrificeCurrentAttacker,
                    players: PlayerSet::Targeted,
                    filter: SacrificeFilter::CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2, 1, 2, 2, 3]),
    mode_costs: Some(&[
        ManaCost::ZERO,
        ManaCost::ZERO,
        generic(2),
        ManaCost::ZERO,
        generic(2),
        generic(2),
        generic(4),
    ]),
    ..CardRules::EMPTY
};
