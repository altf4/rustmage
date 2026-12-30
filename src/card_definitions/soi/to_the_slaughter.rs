const KINDS: u16 = CREATURE_KIND | PLANESWALKER_KIND;
const FILTER: SacrificeFilter = SacrificeFilter {
    kinds: KINDS,
    ..SacrificeFilter::ANY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 2,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeDistinctCardTypes(KINDS),
                amount: AmountValue::Fixed(2),
                players: PlayerSet::Targeted,
                filter: FILTER,
                optional_skip: None,
            },
            Instruction::Skip(1),
            Instruction::sacrifice(PlayerSet::Targeted, FILTER, 1),
        ],
    ),
    ..CardRules::EMPTY
};
