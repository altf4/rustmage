const BLESSED: StepGuard = StepGuard::Expression {
    value: StatValue::HasCitysBlessing,
    minimum: Some(1),
    maximum: None,
};
const NOT_BLESSED: StepGuard = StepGuard::Expression {
    value: StatValue::HasCitysBlessing,
    minimum: None,
    maximum: Some(0),
};

const CREATURE: SacrificeFilter = SacrificeFilter {
    kinds: 1,
    keywords: Keywords::NONE,
    source_only: false,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Ascend,
            Instruction::If {
                guard: NOT_BLESSED,
                skip: 1,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: CREATURE,
                amount: 1,
                optional_skip: None,
            },
            Instruction::If {
                guard: BLESSED,
                skip: 1,
            },
            Instruction::ChooseHalfRoundedUp {
                players: PlayerSet::Opponent,
                kind: EffectChoiceKind::Sacrifice,
                filter: CREATURE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
