pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                tokens: Some(false),
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokenSizedFromSacrificedToughness { token: Card(7800) }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Zombie"),
                ..CreatureFilter::YOURS
            },
            Keywords::FLYING,
        ))],
    }],
    ..CardRules::EMPTY
};
