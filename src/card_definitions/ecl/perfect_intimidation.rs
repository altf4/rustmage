// Direct typed behavior from complete pinned Oracle and XMage sources.
const EXILE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::ExileFromHand,
    players: PlayerSet::Targeted,
    filter: SacrificeFilter::ANY,
    amount: AmountValue::Fixed(2),
    optional_skip: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent exiles two cards from their hand.",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[EXILE],
        },
        SpellMode {
            text: "Remove all counters from target creature.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::RemoveAllCounters],
        },
        SpellMode {
            text: "Choose both.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Player {
                    opponent_only: true,
                }),
                TargetSpec::one(TargetRule::Creature),
            ]),
            program: &[
                Instruction::SelectGroup(0),
                EXILE,
                Instruction::SelectGroup(1),
                Instruction::RemoveAllCounters,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
