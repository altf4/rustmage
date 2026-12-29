const TAP_MANA: ActivatedAbility = ActivatedAbility::TAP_ANY_COLOR;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        TAP_MANA,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::ExileGraveTargetsLinked],
            ..TAP_MANA
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LinkedExilePaidCast {
            filter: CastFilter::CreatureSubtype("Dinosaur"),
            entry_counter: Some(CounterKind::Finality),
        }],
    }],
    ..CardRules::EMPTY
};
