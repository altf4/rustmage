const BLESSED: StepGuard = StepGuard::at_least(StatValue::HasCitysBlessing, 1);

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
            Instruction::ChooseHalf {
                players: PlayerSet::Opponent,
                kind: EffectChoiceKind::Sacrifice,
                filter: CREATURE,
                round_up: true,
            },
            Instruction::Skip(1),
            Instruction::sacrifice(PlayerSet::Opponent, CREATURE, 1),
        ],
    ),
    ..CardRules::EMPTY
};
