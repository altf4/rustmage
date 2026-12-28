const TUTOR: Instruction = Instruction::search_required(SearchSpec {
    filter: SearchFilter::Any,
    maximum: 1,
    destination: SearchDestination::Hand,
    tapped: false,
    reveal: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[TUTOR]),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 0,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        once_per_turn: false,
        sorcery: false,
        cycling: true,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
