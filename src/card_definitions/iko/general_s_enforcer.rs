pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
            subtypes: &["Human"],
            creature_only: false,
            other: false,
            legendary: true,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            colored: [1, 0, 1, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[
            Instruction::exile_checking_type(CREATURE_KIND),
            Instruction::if_any_counted(1),
            Instruction::create_tokens(Card::from_catalogue_id(5241), 1),
        ],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
