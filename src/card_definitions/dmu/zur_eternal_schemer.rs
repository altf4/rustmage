const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                required_kinds: ENCHANTMENT_KIND,
                ..CreatureFilter::YOURS
            },
            Keywords::DEATHTOUCH
                .union(Keywords::LIFELINK)
                .union(Keywords::HEXPROOF),
        ))],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(ENCHANTMENT_KIND),
            predicate: &TargetPredicate::WithoutSubtype("Aura"),
        }),
        program: &[Instruction::AnimateTargetsWithManaValueBase],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
