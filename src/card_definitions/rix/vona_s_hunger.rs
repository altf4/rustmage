const BLESSED: StepGuard = StepGuard::Expression {
    value: StatValue::HasCitysBlessing,
    minimum: Some(1),
    maximum: None,
};

const CREATURE: SacrificeFilter = SacrificeFilter::CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Ascend,
            Instruction::If {
                guard: BLESSED,
                skip: 2,
            },
            Instruction::ChooseHalfRoundedUp {
                players: PlayerSet::Opponent,
                kind: EffectChoiceKind::Sacrifice,
                filter: CREATURE,
            },
            Instruction::Skip(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: CREATURE,
                amount: 1,
                optional_skip: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
