const BONUS: ScalingModifier = ScalingModifier::source(StatValue::CyclingCardsInGraveyard, 1, 0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            colored: [0; 6],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
        once_per_turn: false,
        sorcery: false,
        cycling: true,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
