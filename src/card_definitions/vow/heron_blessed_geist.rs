pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost {
            generic: 3,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::controlled(ENCHANTMENT_KIND)),
            1,
        ),
        sorcery: true,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5342), 2)],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
