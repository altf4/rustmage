pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
                colors: 8,
                minimum: 5,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledPermanentKeywords {
                kinds: 1,
                other: true,
                keywords: Keywords::HASTE,
            }],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandPermanentSacrifice(SearchFilter::AllOf(
            &[
                SearchFilter::Creature,
                SearchFilter::AnyOf(&[SearchFilter::Colors(8), SearchFilter::Artifact]),
            ],
        ))],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
