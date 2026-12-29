pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::StaticModifier(StaticModifier {
            own_turn: false,
            requires_life_gain: false,
            filter: CreatureFilter::YOURS,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        })],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 5,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        guard: ActivationGuard::OncePerIncarnation(&ActivationGuard::Always),
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: true,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
