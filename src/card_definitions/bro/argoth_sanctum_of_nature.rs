pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                mana_component: true,
                generic: 2,
                colored: [0, 0, 0, 0, 2, 0],
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tokens(Card(5414), 1),
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
            ],
            sorcery: true,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
    ],
    entry: EntryTapped::UnlessControlsLegendaryCreatureOfColor(ChoiceColor::Green),
    ..CardRules::EMPTY
};
